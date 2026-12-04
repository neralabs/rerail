//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b9fea660ddc9dd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v312: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v337: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v395: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: i64;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: u32;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v469: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v46 = (l64(a0)[first(&v1)] as u64);
		v48 = eq64(a0, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = (l64(a1)[first(&v1)] as u64);
		v52 = eq64(a1, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a3)[first(&v1)] as u64);
		v57 = eq64(a3, splat64(v55 as u64));
		v58 = bic_r(v1, v57);
		v59 = orr_r(v54, v58);
		v60 = any(&v59);
		if v60 {
			'b6: {
				v62 = i9769d874318ad4b5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
				v63 = v62;
				v64 = and_r(v1, v63);
				v65 = any(&v64);
				if v65 {
					v71 = id7ca4c8e4274b19f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v64, a0, a1, a2, a3);
					(v74, v75) = (v64, v71);
					break 'b6;
				} else {
					(v74, v75) = (v6, splat(v7 as u32));
					break 'b6;
				}
			}
			v76 = bic_r(v1, v74);
			v77 = any(&v76);
			if v77 {
				'b11: {
					v79 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v76, a0, a2);
					v82 = cne_r(and_r(v79, splat(65535u32 as u32)), splat(21u32 as u32));
					v83 = and_r(v76, v82);
					v84 = any(&v83);
					if v84 {
						sta_u32(a3, v83, a2);
						v88 = bsl_r(v83, splat(4u32 as u32), v75);
						v89 = orr_r(v74, v83);
						(v92, v93) = (v89, v88);
						break 'b11;
					} else {
						(v92, v93) = (v74, v75);
						break 'b11;
					}
				}
				v94 = bic_r(v76, v92);
				v95 = any(&v94);
				if v95 {
					v97 = add64(a0, splat64(8u64 as u64));
					v98 = lda_u64(v97, v94);
					v99 = add64(a0, splat64(32u64 as u64));
					v100 = lda_u64(v97, v94);
					v101 = i4f71221a7a5d2b49(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v94, v98, v99, v100, a2);
					(v104, v105, v106, v107) = (v94, v101, splat(0u32 as u32), splat(4294967295u32 as u32));
					'l14: loop {
						'b19: {
							v108 = any(&v104);
							if v108 {
								v118 = cne_r(v105, splat(4294967295u32 as u32));
								v119 = and_r(v104, v118);
								v120 = any(&v119);
								if v120 {
									v123 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v119, a0, v105);
									v128 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v123, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
									v129 = and_r(v119, v128);
									v131 = ceq_r(v106, splat(0u32 as u32));
									v132 = bic_r(v129, v131);
									v134 = bsl_r(v129, bsl_r(v132, v107, v105), v107);
									v136 = bsl_r(v129, add_r(v106, splat(1u32 as u32)), v106);
									v137 = bic_r(v119, v92);
									v138 = any(&v137);
									if v138 {
										v141 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v137, a0, a2, v105);
										v142 = bsl_r(v137, v141, v105);
										(v104, v105, v106, v107) = (v137, v142, v136, v134);
										continue 'l14;
									} else {
										(v110, v111) = (v136, v134);
										break 'b19;
									}
								} else {
									(v110, v111) = (v106, v107);
									break 'b19;
								}
							} else {
								(v110, v111) = (v106, v107);
								break 'b19;
							}
						}
						'b24: {
							v113 = cne_r(v110, splat(1u32 as u32));
							v114 = and_r(v94, v113);
							v115 = any(&v114);
							if v115 {
								sta_u32(a3, v114, a2);
								v146 = bsl_r(v114, splat(5u32 as u32), v93);
								v147 = orr_r(v92, v114);
								(v150, v151) = (v147, v146);
								break 'b24;
							} else {
								(v150, v151) = (v92, v93);
								break 'b24;
							}
						}
						v152 = bic_r(v94, v150);
						v153 = any(&v152);
						if v153 {
							'b29: {
								v155 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v152, a0, v111, 29u32);
								v157 = cne_r(v155, splat(4294967295u32 as u32));
								v158 = and_r(v152, v157);
								v159 = any(&v158);
								if v159 {
									sta_u32(a3, v158, v111);
									v163 = bsl_r(v158, splat(6u32 as u32), v151);
									v164 = orr_r(v150, v158);
									(v167, v168) = (v164, v163);
									break 'b29;
								} else {
									(v167, v168) = (v150, v151);
									break 'b29;
								}
							}
							v169 = bic_r(v152, v167);
							v170 = any(&v169);
							if v170 {
								'b34: {
									v172 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v169, a0, a2, 28u32);
									v174 = cne_r(v172, splat(4294967295u32 as u32));
									v175 = and_r(v169, v174);
									v176 = any(&v175);
									if v176 {
										sta_u32(a3, v175, a2);
										v180 = bsl_r(v175, splat(7u32 as u32), v168);
										v181 = orr_r(v167, v175);
										(v184, v185) = (v181, v180);
										break 'b34;
									} else {
										(v184, v185) = (v167, v168);
										break 'b34;
									}
								}
								v186 = bic_r(v169, v184);
								v187 = any(&v186);
								if v187 {
									v189 = fla(cx.fp as u64 + 1792, 8);
									v190 = i41abb8709723c5a6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v186, a0, v111, v189, a3);
									v192 = cne_r(v190, splat(4294967295u32 as u32));
									v193 = and_r(v186, v192);
									v194 = bsl_r(v193, v190, v185);
									v195 = orr_r(v184, v193);
									v196 = bic_r(v186, v195);
									v197 = any(&v196);
									if v197 {
										'b41: {
											v200 = add64(a0, splat64(168u64 as u64));
											v201 = lda_u64(v200, v196);
											v202 = cat_w(a2, R([vdupq_n_u32(0); 1]));
											v203 = ld64n((cx.fp as u64 + 1792) as u64);
											i114e214e0b160e7f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v196, a1, 0u32, v201, v202, v203, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
											v205 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v196, a0, v111, 30u32);
											v207 = cne_r(v205, splat(4294967295u32 as u32));
											v208 = and_r(v196, v207);
											v209 = any(&v208);
											if v209 {
												v212 = i17a75dedf92817c5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v208, a0, a1, a2, splat((-1i64 as i32) as u32), v205, a3);
												v214 = cne_r(v212, splat(4294967295u32 as u32));
												v215 = and_r(v208, v214);
												v216 = bsl_r(v215, v212, v194);
												v217 = orr_r(v195, v215);
												(v220, v221) = (v217, v216);
												break 'b41;
											} else {
												(v220, v221) = (v195, v194);
												break 'b41;
											}
										}
										v222 = bic_r(v196, v220);
										v223 = any(&v222);
										if v223 {
											v225 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v222, a0, a2, 27u32);
											v227 = ceq_r(v225, splat(4294967295u32 as u32));
											v228 = and_r(v222, v227);
											v229 = bsl_r(v228, splat(4294967295u32 as u32), v221);
											v230 = orr_r(v220, v228);
											v231 = bic_r(v222, v230);
											v232 = any(&v231);
											if v232 {
												'b48: {
													v235 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v231, a0, v225);
													v238 = cne_r(and_r(v235, splat(65535u32 as u32)), splat(23u32 as u32));
													v239 = and_r(v231, v238);
													v240 = any(&v239);
													if v240 {
														sta_u32(a3, v239, v225);
														v244 = bsl_r(v239, splat(8u32 as u32), v229);
														v245 = orr_r(v230, v239);
														(v248, v249) = (v245, v244);
														break 'b48;
													} else {
														(v248, v249) = (v230, v229);
														break 'b48;
													}
												}
												v250 = bic_r(v231, v248);
												v251 = any(&v250);
												if v251 {
													v253 = lda_u64(v97, v250);
													v254 = lda_u64(v97, v250);
													v255 = i4f71221a7a5d2b49(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v250, v253, v99, v254, v225);
													(v258, v259, v260, v261, v262) = (v250, v255, v248, splat((0i64 as i32) as u32), v249);
													'l51: loop {
														'b56: {
															v263 = any(&v258);
															if v263 {
																v271 = cne_r(v259, splat(4294967295u32 as u32));
																v272 = and_r(v258, v271);
																v273 = any(&v272);
																if v273 {
																	'b61: {
																		v276 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v272, a0, v259);
																		v278 = ceq_r(v276, R([vdupq_n_u32(0); 1]));
																		v279 = and_r(v272, v278);
																		v280 = bic_r(v272, v279);
																		v281 = bic_r(v280, v260);
																		v282 = any(&v281);
																		if v282 {
																			'b62: {
																				v285 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v281, a0, v259);
																				v286 = and_r(v285, splat(65535u32 as u32));
																				v288 = ceq_r(v286, splat(25u32 as u32));
																				v289 = and_r(v281, v288);
																				v290 = bic_r(v281, v288);
																				v291 = any(&v289);
																				if v291 {
																					v301 = lda_u64(add64(a0, splat64(176u64 as u64)), v289);
																					v302 = ieae9dbce41b1e7d3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v289, a0, a1, a2, v261, v301, v259, a3);
																					v304 = cne_r(v302, splat(4294967295u32 as u32));
																					v305 = and_r(v289, v304);
																					v306 = bsl_r(v305, v302, v262);
																					v307 = orr_r(v260, v305);
																					(v310, v311) = (v306, v307);
																					break 'b62;
																				} else {
																					(v310, v311) = (v262, v260);
																					break 'b62;
																				}
																			}
																			'b69: {
																				v312 = any(&v290);
																				if v312 {
																					'b72: {
																						v315 = ceq_r(v286, splat(26u32 as u32));
																						v316 = and_r(v290, v315);
																						v317 = bic_r(v290, v315);
																						v318 = any(&v316);
																						if v318 {
																							'b73: {
																								v328 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v316, a0, v259, 33u32);
																								v330 = ceq_r(v328, splat(4294967295u32 as u32));
																								v331 = and_r(v316, v330);
																								v332 = any(&v331);
																								if v332 {
																									sta_u32(a3, v331, v259);
																									v340 = bsl_r(v331, splat(9u32 as u32), v310);
																									v341 = orr_r(v311, v331);
																									(v344, v345) = (v341, v340);
																									break 'b73;
																								} else {
																									(v344, v345) = (v311, v310);
																									break 'b73;
																								}
																							}
																							v346 = bic_r(v316, v279);
																							v347 = bic_r(v346, v344);
																							v348 = any(&v347);
																							if v348 {
																								'b85: {
																									v350 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v347, a0, v328);
																									v353 = cne_r(and_r(v350, splat(65535u32 as u32)), splat(25u32 as u32));
																									v354 = and_r(v347, v353);
																									v355 = any(&v354);
																									if v355 {
																										sta_u32(a3, v354, v328);
																										v359 = bsl_r(v354, splat(10u32 as u32), v345);
																										v360 = orr_r(v344, v354);
																										(v363, v364) = (v360, v359);
																										break 'b85;
																									} else {
																										(v363, v364) = (v344, v345);
																										break 'b85;
																									}
																								}
																								v365 = bic_r(v347, v279);
																								v366 = bic_r(v365, v363);
																								v367 = any(&v366);
																								if v367 {
																									v370 = lda_u64(add64(a0, splat64(184u64 as u64)), v366);
																									v371 = ieae9dbce41b1e7d3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v366, a0, a1, a2, v261, v370, v328, a3);
																									v373 = cne_r(v371, splat(4294967295u32 as u32));
																									v374 = and_r(v366, v373);
																									v375 = bsl_r(v374, v371, v364);
																									v376 = orr_r(v363, v374);
																									(v335, v336) = (v375, v376);
																									break 'b72;
																								} else {
																									(v335, v336) = (v364, v363);
																									break 'b72;
																								}
																							} else {
																								(v335, v336) = (v345, v344);
																								break 'b72;
																							}
																						} else {
																							(v335, v336) = (v310, v311);
																							break 'b72;
																						}
																					}
																					v337 = any(&v317);
																					if v337 {
																						'b84: {
																							v380 = ceq_r(v286, splat(27u32 as u32));
																							v381 = and_r(v317, v380);
																							v382 = bic_r(v317, v380);
																							v383 = any(&v381);
																							if v383 {
																								'b86: {
																									v386 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v381, a0, v259, 35u32);
																									v388 = ceq_r(v386, splat(4294967295u32 as u32));
																									v389 = and_r(v381, v388);
																									v390 = any(&v389);
																									if v390 {
																										sta_u32(a3, v389, v259);
																										v398 = bsl_r(v389, splat(11u32 as u32), v335);
																										v399 = orr_r(v336, v389);
																										(v402, v403) = (v399, v398);
																										break 'b86;
																									} else {
																										(v402, v403) = (v336, v335);
																										break 'b86;
																									}
																								}
																								v404 = bic_r(v381, v279);
																								v405 = bic_r(v404, v402);
																								v406 = any(&v405);
																								if v406 {
																									v408 = lda_u64(v200, v405);
																									v409 = sx64(v261);
																									v410 = ((-1i64 as i32) as i64);
																									v412 = lda_u64(add64(a0, splat64(192u64 as u64)), v405);
																									v413 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v405, a0, v386);
																									i114e214e0b160e7f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v405, a1, 1u32, v408, v202, v409, splat64(v410 as u64), v412, v413);
																									(v417, v418, v419, v420) = (v405, splat(0u32 as u32), v403, v402);
																									'l93: loop {
																										v421 = any(&v417);
																										if v421 {
																											v424 = clt_r(v418, splat(2u32 as u32));
																											v425 = and_r(v417, v424);
																											v426 = any(&v425);
																											if v426 {
																												'b100: {
																													v430 = ceq_r(v418, splat(0u32 as u32));
																													v431 = bic_r(v425, v430);
																													v433 = (words1(bsl_r(v431, splat(36u32 as u32), splat(34u32 as u32)))[first(&v425)] as u32);
																													v434 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v425, a0, v259, v433);
																													v436 = ceq_r(v434, splat(4294967295u32 as u32));
																													v437 = and_r(v425, v436);
																													v438 = any(&v437);
																													if v438 {
																														sta_u32(a3, v437, v259);
																														v442 = bsl_r(v437, splat(12u32 as u32), v419);
																														v443 = orr_r(v420, v437);
																														(v446, v447) = (v443, v442);
																														break 'b100;
																													} else {
																														(v446, v447) = (v420, v419);
																														break 'b100;
																													}
																												}
																												'b103: {
																													v448 = bic_r(v425, v446);
																													v449 = any(&v448);
																													if v449 {
																														v451 = lda_u64(v200, v448);
																														v452 = cat_w(v418, R([vdupq_n_u32(0); 1]));
																														i114e214e0b160e7f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v448, a1, 2u32, v451, v202, v409, splat64(v410 as u64), v452, cat_w(v434, R([vdupq_n_u32(0); 1])));
																														v455 = i340c8abc8da89411(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v448, a0, a1, v434, a3);
																														v457 = cne_r(v455, splat(4294967295u32 as u32));
																														v458 = and_r(v448, v457);
																														v459 = bsl_r(v458, v455, v447);
																														v460 = orr_r(v446, v458);
																														(v463, v464) = (v460, v459);
																														break 'b103;
																													} else {
																														(v463, v464) = (v446, v447);
																														break 'b103;
																													}
																												}
																												v465 = bic_r(v425, v463);
																												v466 = any(&v465);
																												if v466 {
																													v469 = bsl_r(v465, add_r(v418, splat(1u32 as u32)), v418);
																													(v417, v418, v419, v420) = (v465, v469, v464, v463);
																													continue 'l93;
																												} else {
																													(v393, v394) = (v464, v463);
																													break 'b84;
																												}
																											} else {
																												(v393, v394) = (v419, v420);
																												break 'b84;
																											}
																										} else {
																											(v393, v394) = (v419, v420);
																											break 'b84;
																										}
																									}
																								} else {
																									(v393, v394) = (v403, v402);
																									break 'b84;
																								}
																							} else {
																								(v393, v394) = (v335, v336);
																								break 'b84;
																							}
																						}
																						v395 = any(&v382);
																						if v395 {
																							sta_u32(a3, v382, v259);
																							v473 = bsl_r(v382, splat(13u32 as u32), v393);
																							v474 = orr_r(v394, v382);
																							(v321, v322) = (v474, v473);
																							break 'b69;
																						} else {
																							(v321, v322) = (v394, v393);
																							break 'b69;
																						}
																					} else {
																						(v321, v322) = (v336, v335);
																						break 'b69;
																					}
																				} else {
																					(v321, v322) = (v311, v310);
																					break 'b69;
																				}
																			}
																			v323 = bic_r(v281, v279);
																			v324 = bic_r(v323, v321);
																			v326 = bsl_r(v324, add_r(v261, splat((1i64 as i32) as u32)), v261);
																			(v294, v295, v296) = (v321, v326, v322);
																			break 'b61;
																		} else {
																			(v294, v295, v296) = (v260, v261, v262);
																			break 'b61;
																		}
																	}
																	v297 = bic_r(v272, v294);
																	v298 = any(&v297);
																	if v298 {
																		v477 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v297, a0, v225, v259);
																		v478 = bsl_r(v297, v477, v259);
																		(v258, v259, v260, v261, v262) = (v297, v478, v294, v295, v296);
																		continue 'l51;
																	} else {
																		(v265, v266) = (v294, v296);
																		break 'b56;
																	}
																} else {
																	(v265, v266) = (v260, v262);
																	break 'b56;
																}
															} else {
																(v265, v266) = (v260, v262);
																break 'b56;
															}
														}
														v267 = bic_r(v250, v265);
														v268 = bsl_r(v267, splat(4294967295u32 as u32), v266);
														v69 = v268;
														break 'b5;
													}
												} else {
													v69 = v249;
													break 'b5;
												}
											} else {
												v69 = v229;
												break 'b5;
											}
										} else {
											v69 = v221;
											break 'b5;
										}
									} else {
										v69 = v194;
										break 'b5;
									}
								} else {
									v69 = v185;
									break 'b5;
								}
							} else {
								v69 = v168;
								break 'b5;
							}
						} else {
							v69 = v151;
							break 'b5;
						}
					}
				} else {
					v69 = v93;
					break 'b5;
				}
			} else {
				v69 = v75;
				break 'b5;
			}
		} else {
			v67 = i6572db824dce4b95(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v46, v50, a2, v55);
			v69 = v67;
			break 'b5;
		}
	}
	return v69;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c82f6b30e64313d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<2>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	'b3: {
		v3 = k;
		v18 = lo::<1, 2>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 1])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c834ab7089b788c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	'b5: {
		v0 = k;
		v9 = 0i64;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v20 = v19;
				v21 = and_r(v0, v20);
				v22 = bic_r(v0, v20);
				v23 = any(&v21);
				if v23 {
					v29 = add64(a0, splat64(32u64 as u64));
					v31 = lda_u64(add64(a0, splat64(8u64 as u64)), v21);
					v33 = lda_u32(add64(a0, splat64(20u64 as u64)), v21);
					v38 = lda_u32(add64(v31, cat_w(add_r(v33, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v21);
					v39 = if04a51433163d3e6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v21, v29, v38, a2);
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v43 = any(&v22);
			if v43 {
				v45 = lda_u64(a0, v22);
				v47 = lda_u32(add64(a0, splat64(16u64 as u64)), v22);
				v49 = i6535045211cbf738(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v22, v45, add_r(v47, splat(40u32 as u32)), a1, a2);
				v51 = bsl_w(v22, v49, v42);
				v27 = v51;
				break 'b5;
			} else {
				v27 = v42;
				break 'b5;
			}
		} else {
			v25 = ib6d9e84d2bb02715(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c8afeea75f2c456(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: u32;
	let mut v217: bool;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v253: R<2>;
	let mut v257: u64;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v285: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 101376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 216);
				v112 = fla(cx.fp as u64 + 26880, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v66, v69, true);
				v114 = fla(cx.fp as u64 + 104448, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v99, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v99, 216);
				v117 = fla(cx.fp as u64 + 33792, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20180, 216);
				v122 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v123 = fla(cx.fp as u64 + 35840, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 87552, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 87552, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38144, 104);
				v143 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 84480, 64);
				cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 41472, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 110592, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110592), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 110592, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110592), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v172 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v99);
				v176 = lda_u32(add64(v170, splat64(24u64 as u64)), v99);
				v178 = clt_r(v176, v174);
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, splat(0u32 as u32), v174);
				v182 = clt_r(v80, v180);
				v183 = and_r(v99, v182);
				v184 = bic_r(v99, v182);
				v185 = any(&v183);
				if v185 {
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v183, 64);
					v188 = fla(cx.fp as u64 + 86528, 16);
					v189 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v183, v189, |j| (((cx.fp as u64 + 86528)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v191 = fla(cx.fp as u64 + 86536, 16);
					v192 = fla(cx.fp as u64 + 84504, 64);
					v193 = ld_u32(((cx.fp as u64 + 84504)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v183, v193, |j| (((cx.fp as u64 + 86536)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v195 = fla(cx.fp as u64 + 86540, 16);
					v196 = fla(cx.fp as u64 + 84524, 64);
					v197 = ld_u32(((cx.fp as u64 + 84524)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v183, v197, |j| (((cx.fp as u64 + 86540)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v199 = fla(cx.fp as u64 + 87040, 16);
					cpy(at((cx.fp as u64 + 87040), iota(0), 16), at((cx.fp as u64 + 86528), iota(0), 16), &v183, 16);
					v201 = fla(cx.fp as u64 + 45056, 16);
					cpy(at((cx.fp as u64 + 45056), iota(0), 16), at((cx.fp as u64 + 87040), iota(0), 16), &v183, 16);
					v203 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v204 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v205 = fla(cx.fp as u64 + 33808, 64);
					v206 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
					v207 = fla(cx.fp as u64 + 33812, 64);
					v208 = ld_u32(((cx.fp as u64 + 33812)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v183, 64);
					v210 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v212 = lda_u32(add64(v210, splat64(0u64 as u64)), v183);
					v213 = (((cx.fp as u64 + 33808).wrapping_add(first(&v183) as u64 * 64)) as *const u32).read_unaligned();
					i70153ad00f8a5038(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v183, v201, v203, 24u32, v204, v213, v208, v212, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v217 = any(&v184);
			if v217 {
				'b24: {
					v219 = fla(cx.fp as u64 + 54784, 480);
					v220 = (l64(v111)[first(&v184)] as u64);
					v222 = eq64(v111, splat64(v220 as u64));
					v223 = bic_r(v184, v222);
					v225 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
					v226 = bic_r(v184, v225);
					v227 = orr_r(v223, v226);
					v228 = any(&v227);
					if v228 {
						ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v111, splat64(v140 as u64));
						v232 = fla(cx.fp as u64 + 121856, 480);
						cpy(at((cx.fp as u64 + 54784), iota(0), 480), at((cx.fp as u64 + 121856), iota(0), 480), &v184, 480);
						break 'b24;
					} else {
						ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v220, v140);
						v236 = fla(cx.fp as u64 + 121856, 480);
						cpy(at((cx.fp as u64 + 54784), iota(0), 480), at((cx.fp as u64 + 121856), iota(0), 480), &v184, 480);
						break 'b24;
					}
				}
				'b27: {
					v239 = fla(cx.fp as u64 + 45568, 288);
					v240 = (l64(v141)[first(&v184)] as u64);
					v242 = eq64(v141, splat64(v240 as u64));
					v243 = bic_r(v184, v242);
					v244 = (l64(v219)[first(&v184)] as u64);
					v246 = eq64(v219, splat64(v244 as u64));
					v247 = bic_r(v184, v246);
					v248 = orr_r(v243, v247);
					v249 = orr_r(v248, v226);
					v250 = any(&v249);
					if v250 {
						i5f7a50897e3d520e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v141, v219, splat64(v140 as u64));
						v253 = fla(cx.fp as u64 + 112640, 288);
						cpy(at((cx.fp as u64 + 45568), iota(0), 288), at((cx.fp as u64 + 112640), iota(0), 288), &v184, 288);
						break 'b27;
					} else {
						if1be9154bd37cd61(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v240, v244, v140);
						v257 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 45568), iota(0), 288), [(v257 as u64); 8], &v184, 288);
						break 'b27;
					}
				}
				'b30: {
					v260 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v261 = ld_u64(((cx.fp as u64 + 38144)) as *const u8, iota(0), 104);
					v262 = fla(cx.fp as u64 + 38168, 104);
					v263 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
					v264 = fla(cx.fp as u64 + 38172, 104);
					v265 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
					v266 = fla(cx.fp as u64 + 70144, 216);
					v267 = any(&v223);
					if v267 {
						i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v111);
						v270 = fla(cx.fp as u64 + 100352, 216);
						cpy(at((cx.fp as u64 + 70144), iota(0), 216), at((cx.fp as u64 + 100352), iota(0), 216), &v184, 216);
						break 'b30;
					} else {
						ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v220);
						v274 = fla(cx.fp as u64 + 100352, 216);
						cpy(at((cx.fp as u64 + 70144), iota(0), 216), at((cx.fp as u64 + 100352), iota(0), 216), &v184, 216);
						break 'b30;
					}
				}
				'b33: {
					v277 = ld_u32(((cx.fp as u64 + 70144)) as *const u8, iota(0), 216);
					v278 = fla(cx.fp as u64 + 77056, 216);
					if v267 {
						i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v111);
						v281 = fla(cx.fp as u64 + 100352, 216);
						cpy(at((cx.fp as u64 + 77056), iota(0), 216), at((cx.fp as u64 + 100352), iota(0), 216), &v184, 216);
						break 'b33;
					} else {
						ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v220);
						v285 = fla(cx.fp as u64 + 100352, 216);
						cpy(at((cx.fp as u64 + 77056), iota(0), 216), at((cx.fp as u64 + 100352), iota(0), 216), &v184, 216);
						break 'b33;
					}
				}
				v289 = ld_u32(((cx.fp as u64 + 77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v290 = add_r(v277, v289);
				cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v184, 64);
				v292 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v294 = lda_u32(add64(v292, splat64(4u64 as u64)), v184);
				v295 = mul_r(v290, v294);
				i36327077f44c811d(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v184, v239, v260, 32u32, v261, v263, v265, v295, sub_r(v80, v180));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c99dd9484ded4c6(cx: Cx) {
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
	i4578a3b5a774c65e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2caa48f756c0bc95(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<1>;
	'b4: {
		v3 = k;
		v18 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(splat(v18 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v22 = i513207331a6d07f1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v20, v21);
		v25 = v18.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v25)) {
			v28 = 1u32;
			'l3: loop {
				v29 = v28.wrapping_mul(2u32);
				v30 = any(&v3);
				if v30 {
					if ((v29 < v25)) {
						v28 = v29;
						continue 'l3;
					} else {
						v32 = v29;
						break 'b4;
					}
				} else {
					v32 = v29;
					break 'b4;
				}
			}
		} else {
			v32 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v33 = a2.wrapping_add(232u64);
		v35 = i744675d6c0b9b01e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v33, v20, v22, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(splat(v18 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
		v36 = if56775f03da66d59(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, 0u64, 0u32, v35);
		v37 = mul_r(v21, splat(v32 as u32));
		v39 = lo::<1, 2>(shr64(v35, (32u64 as u32) % 64));
		v43 = i16730af7480cbf1b(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, a1, v20, v32, add_r(v37, and_r(v39, splat(v32.wrapping_sub(1u32) as u32))));
		v44 = lo::<1, 2>(v36);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = and_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			{ let a = at(0u64.wrapping_add((a1 as u64)), v43, 1); let xs = words1(v44); let ys = [0; 8]; let b = bits(&v47); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			break 'b11;
		} else {
			break 'b11;
		}
	}
	v63 = lo::<1, 2>(shr64(v36, (32u64 as u32) % 64));
	v65 = cne_r(v63, splat(0u32 as u32));
	v66 = and_r(v3, v65);
	v67 = any(&v66);
	if v67 {
		{ let a = at(0u64.wrapping_add((a1 as u64)).wrapping_add(4u64), v43, 1); let xs = words1(v63); let ys = [0; 8]; let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
		return ;
	} else {
		return ;
	}
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cb2c2d21619cb44(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(340u64 as u64)), v0);
			v21 = lda_u32(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = ic3772a77e3af296a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cbe70177ce67d27(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(v20, a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v20), R([vdupq_n_u32(0); 1]))), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 1]));
						v39 = bsl_w(v26, orr_r(v21, shlv64(v34, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v20), R([vdupq_n_u32(0); 1]))), splat(63)))), v21);
						if v27 {
							v43 = bsl_r(v26, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21) = (v26, v43, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = ie1dc3c2f69d2760f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cca7e06968d9fca(cx: Cx) {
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
	i81b60f82df609901(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cf483cd96a12ed8(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla(cx.fp as u64 + 8960, 368);
			v20 = (cx.fp as u64 + 20736);
			icf8f75c62a4db939(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = (cx.fp as u64 + 64512);
			{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v20 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), [(v20 as u64); 8], &v1, 368);
			v25 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 2u32);
							v43 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 3u32);
							v44 = (!a3);
							if v44 {
								v47 = lt64s(splat64(a4 as u64), v42);
								v48 = eq64(splat64(a4 as u64), v42);
								v53 = bsl_r(v38, ceq_r(orr_r(v47, and_r(v48, lt64s(splat64(a5 as u64), v43))), R([vdupq_n_u32(0); 1])), splat(if v44 { u32::MAX } else { 0 }));
								v56 = v53;
								break 'b11;
							} else {
								v56 = splat(if v44 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v57 = v56;
							v58 = and_r(v38, v57);
							v59 = bic_r(v38, v58);
							v60 = any(&v59);
							if v60 {
								'b17: {
									v62 = ceq_r(v31, splat(4294967295u32 as u32));
									v63 = v62;
									v64 = bic_r(v59, v63);
									v65 = any(&v64);
									if v65 {
										v72 = lt64s(v42, v32);
										v73 = eq64(v42, v32);
										v77 = bsl_r(v64, orr_r(v72, and_r(v73, lt64s(v43, v33))), v62);
										v80 = v77;
										break 'b17;
									} else {
										v80 = v62;
										break 'b17;
									}
								}
								v81 = v80;
								v82 = and_r(v59, v81);
								v83 = bsl_r(v82, v30, v31);
								v84 = bsl_w(v82, v42, v32);
								v85 = bsl_w(v82, v43, v33);
								(v68, v69, v70) = (v83, v84, v85);
								break 'b16;
							} else {
								(v68, v69, v70) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v87 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v88 = bsl_r(v38, v87, v30);
							(v29, v30, v31, v32, v33) = (v38, v88, v68, v69, v70);
							continue 'l4;
						} else {
							v27 = v68;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `enc_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d2f67535f3e3a39(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v42: bool;
	let mut v33: R<1>;
	let mut v47: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: u8;
	let mut v66: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v68: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: u8;
	let mut v31: R<1>;
	let mut v52: u32;
	let mut v59: u32;
	'b5: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b8: {
				if v15 {
					'b9: {
						v42 = (a1 < 8u32);
						if v42 {
							v47 = a1;
							break 'b9;
						} else {
							v47 = 8u32;
							break 'b9;
						}
					}
					if ((0u32 < v47)) {
						(v21, v22) = (splat(if false { u32::MAX } else { 0 }), 0u32);
						'l15: loop {
							v23 = v21;
							v24 = bic_r(v14, v23);
							v28 = (((base_on(&v24, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v31 = orr_r(v21, ceq_r(splat(((v28 as u32)) as u32), a2));
							if v15 {
								v52 = v22.wrapping_add(1u32);
								if v15 {
									'b22: {
										if v42 {
											v59 = a1;
											break 'b22;
										} else {
											v59 = 8u32;
											break 'b22;
										}
									}
									if ((v52 < v59)) {
										(v21, v22) = (v31, v52);
										continue 'l15;
									} else {
										v33 = v31;
										break 'b8;
									}
								} else {
									v33 = v31;
									break 'b8;
								}
							} else {
								v33 = v31;
								break 'b8;
							}
						}
					} else {
						v33 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v33 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			}
			'b14: {
				v35 = ceq_r(v33, R([vdupq_n_u32(0); 1]));
				v36 = bic_r(v14, v35);
				v38 = (((base_on(&v36, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
				if ((((v38 as u32)) == 0u32)) {
					v66 = 1u32;
					break 'b14;
				} else {
					v66 = 0u32;
					break 'b14;
				}
			}
			v68 = bsl_r(v14, bsl_r(v36, splat(v66 as u32), splat(2u32 as u32)), splat(0u32 as u32));
			v19 = v68;
			break 'b5;
		} else {
			v19 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v19;
}

/// `k0_args`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d6274f74ea90175(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(32u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i9006433d3ff736fd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, splat64(a0 as u64), v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i114e214e0b160e7f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, splat64(a1 as u64), 2u32, splat64(v51 as u64), v52, v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = i340c8abc8da89411(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, splat64(a0 as u64), splat64(a1 as u64), v24, splat64(a5 as u64));
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, splat64(a0 as u64), a4, v24);
						v75 = bsl_r(v71, v74, v24);
						(v23, v24, v25, v26, v27) = (v71, v75, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d77470e415bd909(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v244: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v219: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v114: R<1>;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i1a44ac13c0ace3af(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v19 = iaa25d37287f7df02(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(splat64(a3 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla(cx.fp as u64 + 11264, 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v38 = fla(cx.fp as u64 + 11520, 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v40 = fla(cx.fp as u64 + 11776, 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v42 = ceq_r(splat(v32 as u32), a2);
								v47 = orr_r(v42, splat(if ((((a3.wrapping_shr(((v32 as u64)) as u32) & 1u64)) != 0u64)) { u32::MAX } else { 0 }));
								v48 = v47;
								v49 = bic_r(v22, v48);
								v50 = any(&v49);
								if v50 {
									v61 = i746b94958039c0f3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v49, a0, a1, v32);
									v63 = bsl_r(v49, ceq_r(v61, R([vdupq_n_u32(0); 1])), v47);
									v66 = v63;
									break 'b16;
								} else {
									v66 = v47;
									break 'b16;
								}
							}
							'b20: {
								v67 = v66;
								v68 = bic_r(v22, v67);
								v69 = any(&v68);
								if v69 {
									v71 = ib6561b986bfac713(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v68, a0, a1, v32);
									v72 = bsl_r(v68, v71, v66);
									v75 = v72;
									break 'b20;
								} else {
									v75 = v66;
									break 'b20;
								}
							}
							'b23: {
								v76 = v75;
								v77 = bic_r(v22, v76);
								v78 = any(&v77);
								if v78 {
									v80 = i09ee20f8e32a922f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v77, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v36, v38);
									v82 = bsl_r(v77, ceq_r(v80, splat(4294967295u32 as u32)), v75);
									v85 = v82;
									break 'b23;
								} else {
									v85 = v75;
									break 'b23;
								}
							}
							'b28: {
								v86 = v85;
								v87 = and_r(v22, v86);
								v88 = bic_r(v22, v87);
								v89 = bic_r(v88, v21);
								v90 = any(&v89);
								if v90 {
									v92 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v89, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v40);
									v93 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11776)) as *const u32).add(8 * r))));
									v95 = ceq_r(v93, splat(0u32 as u32));
									v96 = and_r(v89, v95);
									v97 = orr_r(v87, v96);
									v98 = bic_r(v89, v97);
									v99 = bic_r(v98, v21);
									v100 = any(&v99);
									if v100 {
										(v109, v110, v111) = (v99, splat(0u32 as u32), splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v112 = any(&v109);
												if v112 {
													v124 = clt_r(v110, v18);
													v125 = and_r(v109, v124);
													v126 = any(&v125);
													if v126 {
														'b45: {
															v129 = fla(cx.fp as u64 + 12544, 8);
															{ let i = words1(iota(0)); stj_u64(v125, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v131 = (words1(v110)[first(&v125)] as u32);
															v132 = i1d78fc713efa0a57(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v125, splat64(a0 as u64), splat64(a1 as u64), a2, v131, v129);
															v133 = ceq_r(v132, splat(1u32 as u32));
															v134 = v133;
															v135 = and_r(v125, v134);
															v136 = any(&v135);
															if v136 {
																v139 = ld64n((cx.fp as u64 + 12544) as u64);
																v140 = i6621d402ef99d88f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v135, a0, a1, v139, a3);
																v142 = bsl_r(v135, ceq_r(v140, R([vdupq_n_u32(0); 1])), v133);
																v145 = v142;
																break 'b45;
															} else {
																v145 = v133;
																break 'b45;
															}
														}
														'b52: {
															v146 = v145;
															v147 = and_r(v125, v146);
															v148 = any(&v147);
															if v148 {
																v150 = ld64n((cx.fp as u64 + 12544) as u64);
																v151 = i5658a34d8f64cc22(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v147, a0, a1, v32, v150);
																v153 = bsl_r(v147, ceq_r(v151, R([vdupq_n_u32(0); 1])), v145);
																v156 = v153;
																break 'b52;
															} else {
																v156 = v145;
																break 'b52;
															}
														}
														v157 = v156;
														v158 = and_r(v125, v157);
														v159 = bsl_r(v158, splat(1u32 as u32), v111);
														v160 = bic_r(v125, v21);
														v161 = any(&v160);
														if v161 {
															v164 = bsl_r(v160, add_r(v110, splat(1u32 as u32)), v110);
															(v109, v110, v111) = (v160, v164, v159);
															continue 'l29;
														} else {
															v114 = v159;
															break 'b38;
														}
													} else {
														v114 = v111;
														break 'b38;
													}
												} else {
													v114 = v111;
													break 'b38;
												}
											}
											v116 = cne_r(v114, splat(0u32 as u32));
											v117 = and_r(v99, v116);
											v118 = orr_r(v97, v117);
											v119 = bic_r(v99, v118);
											v120 = bic_r(v119, v21);
											v121 = any(&v120);
											if v121 {
												v167 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
												v169 = cne_r(v167, splat(4294967295u32 as u32));
												v170 = and_r(v120, v169);
												v171 = bic_r(v120, v169);
												v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
												v173 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
												v174 = bsl_r(v171, v173, v172);
												v176 = ceq_r(v174, splat(4294967295u32 as u32));
												v177 = and_r(v120, v176);
												v178 = orr_r(v118, v177);
												v179 = bic_r(v120, v178);
												v180 = bic_r(v179, v21);
												v181 = any(&v180);
												if v181 {
													v184 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v180, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), splat64(a3 as u64), v40);
													v186 = ceq_r(v184, splat(0u32 as u32));
													v187 = and_r(v180, v186);
													v188 = orr_r(v178, v187);
													v189 = bic_r(v180, v188);
													v190 = bic_r(v189, v21);
													v191 = any(&v190);
													if v191 {
														v194 = fla(cx.fp as u64 + 12800, 4);
														{ let i = words1(iota(0)); stj_u32(v190, splat(0u32 as u32), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v196 = fla(cx.fp as u64 + 13056, 4);
														{ let i = words1(iota(0)); stj_u32(v190, splat(0u32 as u32), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v198 = fla(cx.fp as u64 + 13312, 8);
														{ let i = words1(iota(0)); stj_u64(v190, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v200 = i0fd0a56d2a2a81dd(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, a0, a1, v32);
														v201 = i8e9b3ea99df132b5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, v200, v184, v194);
														v202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
														v203 = iee5ec6016a56228a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, splat64(a0 as u64), v174, v201, v202, v198);
														v204 = i17a804dd78011730(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, a0, v174, 0u64, 0u32);
														v205 = ibe18cd6280ab1334(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v174, v184, v204, v196);
														v207 = lt64(v205, v33);
														v208 = and_r(v190, v207);
														v209 = bsl_w(v208, v205, v33);
														v210 = add64(v34, v203);
														v212 = lt64(v210, v34);
														v213 = bic_r(v190, v212);
														v215 = bsl_w(v190, bsl_w(v213, v210, splat64(18446744073709551615u64 as u64)), v34);
														v216 = bsl_r(v190, splat(1u32 as u32), v35);
														(v103, v104, v105) = (v209, v215, v216);
														break 'b28;
													} else {
														(v103, v104, v105) = (v33, v34, v35);
														break 'b28;
													}
												} else {
													(v103, v104, v105) = (v33, v34, v35);
													break 'b28;
												}
											} else {
												(v103, v104, v105) = (v33, v34, v35);
												break 'b28;
											}
										}
									} else {
										(v103, v104, v105) = (v33, v34, v35);
										break 'b28;
									}
								} else {
									(v103, v104, v105) = (v33, v34, v35);
									break 'b28;
								}
							}
							if v23 {
								v219 = v32.wrapping_add(1u32);
								if v23 {
									if ((v219 < v17)) {
										(v32, v33, v34, v35) = (v219, v103, v104, v105);
										continue 'l9;
									} else {
										(v52, v53, v54) = (v105, v103, v104);
										break 'b8;
									}
								} else {
									(v52, v53, v54) = (v105, v103, v104);
									break 'b8;
								}
							} else {
								(v52, v53, v54) = (v105, v103, v104);
								break 'b8;
							}
						}
					} else {
						(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v228 = cne_r(v52, splat(0u32 as u32));
					v229 = and_r(v22, v228);
					v230 = bic_r(v22, v228);
					v231 = any(&v229);
					if v231 {
						v234 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v229, v54, 65536u64);
						v235 = add64(v53, v234);
						v237 = lt64(v235, v53);
						v238 = bic_r(v229, v237);
						v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
						v242 = v239;
						break 'b17;
					} else {
						v242 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v244 = bsl_w(v22, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
				v30 = v244;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `fx_hi`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dddb67b26784a6b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(8u64 as u64));
			v21 = lda_u64(v20, v0);
			v27 = lda_u32(add64(v21, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v29 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
			v30 = ceq_r(v29, splat(2u32 as u32));
			v31 = v30;
			v32 = and_r(v0, v31);
			v34 = lda_u32(add64(a0, splat64(36u64 as u64)), v32);
			v36 = and_r(v30, ceq_r(v34, splat(1u32 as u32)));
			v37 = v36;
			v38 = and_r(v0, v37);
			v40 = lda_u32(add64(a0, splat64(32u64 as u64)), v38);
			v43 = and_r(v36, cne_r(v40, splat(0u32 as u32)));
			v44 = and_r(v0, v43);
			v45 = bic_r(v0, v43);
			v46 = lda_u64(v20, v44);
			v51 = lda_u32(add64(v46, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v44);
			v53 = sub_r(v27, bsl_r(v45, splat(0u32 as u32), v51));
			v57 = v53;
			break 'b3;
		} else {
			v55 = i9dc485016827809b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `enc_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e0db7f861e65a54(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: bool) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v8 = (((a1 as u64)) as *const u32).read_unaligned();
		v10 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if a3 {
			v12 = (v8 == 0u32);
			v15 = v12;
			break 'b3;
		} else {
			v15 = a3;
			break 'b3;
		}
	}
	'b6: {
		if v15 {
			v18 = i6888f44a272a16e2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, v10.wrapping_add(a2), 0u32);
			v21 = v18;
			break 'b6;
		} else {
			v21 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	return v21;
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e54a4e013d2e8e8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = i888488510f25fdc6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2eae2d2092b07f8d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v21 = fla(cx.fp as u64 + 4096, 32);
		v22 = add64(a0, splat64(68u64 as u64));
		v23 = lda_u32(v22, v2);
		v25 = clt_r(a1, v23);
		v26 = bic_r(v2, v25);
		v27 = lda_u32(v22, v26);
		v28 = add64(a0, splat64(80u64 as u64));
		v29 = lda_u32(v28, v26);
		v32 = clt_r(a1, add_r(v27, v29));
		v33 = bic_r(v26, v32);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v26, bsl_r(v33, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v39 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v41 = fla(cx.fp as u64 + 4108, 32);
		v42 = lda_u32(v22, v2);
		v44 = clt_r(a1, v42);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v22, v45);
			v49 = lda_u32(v28, v45);
			v52 = clt_r(a1, add_r(v48, v49));
			v53 = and_r(v45, v52);
			v54 = bic_r(v45, v52);
			v55 = lda_u32(v22, v53);
			v56 = sub_r(a1, v55);
			v57 = lda_u32(v22, v54);
			v58 = sub_r(a1, v57);
			v59 = lda_u32(v28, v54);
			v62 = bsl_r(v45, bsl_r(v54, sub_r(v58, v59), v56), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v65, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v67 = fla(cx.fp as u64 + 4112, 32);
		v68 = add64(a0, splat64(72u64 as u64));
		v69 = lda_u32(v68, v2);
		v71 = ceq_r(v69, splat(2u32 as u32));
		v72 = bic_r(v2, v71);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v72, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v76 = fla(cx.fp as u64 + 4116, 32);
		v77 = lda_u32(v68, v2);
		v79 = ceq_r(v77, splat(2u32 as u32));
		v80 = and_r(v2, v79);
		v81 = bic_r(v2, v79);
		v82 = any(&v80);
		if v82 {
			v85 = lda_u32(add64(a0, splat64(64u64 as u64)), v80);
			v86 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v87 = sub_r(v85, v86);
			v89 = clt_r(splat(4096u32 as u32), v87);
			v90 = bic_r(v80, v89);
			v91 = bsl_r(v90, v87, splat(4096u32 as u32));
			v94 = v91;
			break 'b6;
		} else {
			v94 = splat(v9 as u32);
			break 'b6;
		}
	}
	v96 = lda_u32(add64(a0, splat64(64u64 as u64)), v81);
	{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v81, v96, v94), |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v99 = fla(cx.fp as u64 + 4120, 32);
	v100 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v101 = R(core::array::from_fn(|r| vshlq_u32(v100.0[r], vdupq_n_s32(-7))));
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v113 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ef1f73a0ba3769e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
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
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i7f02f10b1be4c7ca(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i65110573a2de582d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i6438c6c25dfd1125(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `wv_run_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2efa915cf7cd826c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b4: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a2)[first(&v1)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = add64(a0, splat64(176u64 as u64));
			v23 = lda_u64(v22, v1);
			v24 = i39fe94b18d9111a7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v23, a1);
			(v30, v31, v32) = (v1, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				v33 = any(&v30);
				if v33 {
					v35 = lda_u64(v22, v30);
					v39 = lda_u32(add64(v35, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v30);
					v42 = and_r(clt_r(v31, v39), v32);
					v43 = and_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v50 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v24.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v31.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v51 = and_r(v43, v50);
							v52 = any(&v51);
							if v52 {
								v55 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v51, a2, a3, v31);
								v60 = ic48393e234925ca0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v51, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v31)))));
								v62 = bsl_r(v51, eq64(v55, v60), v32);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v32;
								break 'b11;
							}
						}
						if v44 {
							v68 = bsl_r(v43, add_r(v31, splat(1u32 as u32)), v31);
							(v30, v31, v32) = (v43, v68, v65);
							continue 'l3;
						} else {
							v28 = v65;
							break 'b4;
						}
					} else {
						v28 = v32;
						break 'b4;
					}
				} else {
					v28 = v32;
					break 'b4;
				}
			}
		} else {
			v26 = ia734765db6e80c3c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, v15, a3);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f34d161caac1b5f(cx: Cx) {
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
	i6f38d77117ad1b94(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ic_data`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f437fcbc10fd882(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f47fce5301bb2ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = i75959f9f64eafdc3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f5ea72d291808fc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v64 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

