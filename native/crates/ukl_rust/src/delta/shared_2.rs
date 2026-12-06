//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_search`, called.
pub(super) unsafe fn i01d0c99630872dc7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v14: R<2>;
	let mut v19: bool;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v124: bool;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v105: u32;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v156: u32;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v205: R<2>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v234: R<2>;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v534: R<2>;
	let mut v539: R<4>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v237: bool;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v239: R<2>;
	let mut v531: R<2>;
	let mut v554: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v280: R<2>;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v561: R<4>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v556: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v283: bool;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v285: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v583: bool;
	let mut v277: u32;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v590: R<4>;
	let mut v591: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v585: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v349: R<2>;
	let mut v350: u32;
	let mut v351: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v355: bool;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v626: u32;
	let mut v627: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v344: u32;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v628: u64;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v636: R<2>;
	let mut v336: R<4>;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v641: R<2>;
	let mut v645: R<4>;
	let mut v649: R<2>;
	let mut v652: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v389: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v654: u32;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v528: u32;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v428: R<4>;
	let mut v429: R<4>;
	let mut v431: R<4>;
	let mut v433: R<4>;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v440: R<4>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v478: R<4>;
	let mut v480: R<4>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<4>;
	let mut v499: R<4>;
	let mut v500: R<4>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<4>;
	let mut v511: R<4>;
	let mut v512: R<4>;
	let mut v516: R<4>;
	let mut v517: R<4>;
	let mut v522: R<4>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	v31 = 0u64;
	v32 = 0u32;
	(v37, v38, v39, v40, v41) = (v6, 0u32, v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v42 = any(&v37);
			if v42 {
				v51 = lda_u32(add64(a1, splat64(52u64 as u64)), v37);
				v53 = clt_r(splat(v38 as u32), v51);
				v54 = and_r(v37, v53);
				v55 = any(&v54);
				if v55 {
					'b11: {
						v58 = (v38 as u64);
						v61 = ne64(and_r(shr64(a2, (v58 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
						v62 = v61;
						v63 = bic_r(v54, v62);
						v64 = any(&v63);
						if v64 {
							v67 = i551a41cb2c412394(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v63, a0, a1, splat(v38 as u32));
							v69 = bsl_r(v63, ceq_r(v67, R([vdupq_n_u32(0); 2])), v61);
							v72 = v69;
							break 'b11;
						} else {
							v72 = v61;
							break 'b11;
						}
					}
					'b20: {
						v73 = v72;
						v74 = and_r(v54, v73);
						v75 = bic_r(v54, v74);
						v76 = bic_r(v75, v39);
						v77 = any(&v76);
						if v77 {
							v80 = ceq_r(v40, splat(12u32 as u32));
							v81 = and_r(v76, v80);
							v82 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v41);
							v83 = orr_r(v39, v81);
							v84 = bic_r(v76, v74);
							v85 = bic_r(v84, v83);
							v86 = any(&v85);
							if v86 {
								v98 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v40), R([vdupq_n_u32(0); 2])));
								sta_u8(v98, v85, splat(((v38 as u8)) as u32));
								v102 = bsl_r(v85, add_r(v40, splat(1u32 as u32)), v40);
								(v89, v90, v91) = (v83, v102, v82);
								break 'b20;
							} else {
								(v89, v90, v91) = (v83, v40, v82);
								break 'b20;
							}
						} else {
							(v89, v90, v91) = (v39, v40, v41);
							break 'b20;
						}
					}
					v92 = bic_r(v54, v89);
					v93 = any(&v92);
					if v93 {
						v105 = v38.wrapping_add(1u32);
						(v37, v38, v39, v40, v41) = (v92, v105, v89, v90, v91);
						continue 'l1;
					} else {
						(v44, v45, v46) = (v89, v90, v91);
						break 'b6;
					}
				} else {
					(v44, v45, v46) = (v39, v40, v41);
					break 'b6;
				}
			} else {
				(v44, v45, v46) = (v39, v40, v41);
				break 'b6;
			}
		}
		'b14: {
			v47 = bic_r(v6, v44);
			v48 = any(&v47);
			if v48 {
				v109 = clt_r(v45, splat(2u32 as u32));
				v110 = and_r(v47, v109);
				v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v46);
				v112 = orr_r(v44, v110);
				v113 = bic_r(v47, v112);
				v114 = any(&v113);
				if v114 {
					v119 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v45.0[r], vdupq_n_u32(31))))));
					(v122, v123) = (v113, 0u32);
					'l17: loop {
						'b27: {
							v124 = any(&v122);
							if v124 {
								v142 = clt_r(splat(v123 as u32), v119);
								v143 = and_r(v122, v142);
								v144 = any(&v143);
								if v144 {
									sta_u64(add64(a3, cat_w(add_r(a4, splat(24u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 2]))), v143, splat64(18446744073709551615u64 as u64));
									v152 = bic_r(v143, v112);
									v153 = any(&v152);
									if v153 {
										v156 = v123.wrapping_add(1u32);
										(v122, v123) = (v152, v156);
										continue 'l17;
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
						v126 = fla((cx.fp as u64).wrapping_add(10496), 8);
						{ let i = words2(iota(0)); stj_u64(v113, a2, |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v128 = fla((cx.fp as u64).wrapping_add(10752), 8);
						{ let i = words2(iota(0)); stj_u64(v113, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v130 = fla((cx.fp as u64).wrapping_add(11008), 8);
						{ let i = words2(iota(0)); stj_u64(v113, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v132 = i79707a577ab219c4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v113, a0, a1, v126, v128, v130);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v159 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							v160 = i5cdabe541d874598(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v138, a3, a4, v45, v159);
							v162 = add_r(a4, mul_r(splat(24u32 as u32), v160));
							v164 = add64(a3, cat_w(v162, R([vdupq_n_u32(0); 2])));
							v165 = ld64n((cx.fp as u64).wrapping_add(10752) as u64);
							sta_u64(v164, v138, v165);
							v169 = add64(a3, cat_w(add_r(v162, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
							v170 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
							sta_u64(v169, v138, v170);
							v174 = add64(a3, cat_w(add_r(v162, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
							v175 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							sta_u64(v174, v138, v175);
							v177 = add_r(a4, splat(98304u32 as u32));
							sta_u32(add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 2]))), v138, splat(4294967295u32 as u32));
							(v185, v186, v187, v188, v189, v190) = (v138, v160, v137, splat64(v31 as u64), splat(v32 as u32), v136);
							'l32: loop {
								'b37: {
									v191 = any(&v185);
									if v191 {
										v199 = clt_r(v186, v119);
										v200 = and_r(v185, v199);
										v201 = any(&v200);
										if v201 {
											'b43: {
												v205 = add_r(a4, mul_r(splat(24u32 as u32), v186));
												v208 = lda_u64(add64(a3, cat_w(v205, R([vdupq_n_u32(0); 2]))), v200);
												v210 = eq64(v208, splat64(18446744073709551615u64 as u64));
												v211 = and_r(v200, v210);
												v212 = bic_r(v200, v211);
												v213 = bic_r(v212, v187);
												v214 = any(&v213);
												if v214 {
													v220 = lda_u64(add64(a3, cat_w(add_r(v205, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v213);
													v224 = lda_u64(add64(a3, cat_w(add_r(v205, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v213);
													(v234, v235, v236) = (v213, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v237 = any(&v234);
															if v237 {
																v242 = clt_r(splat(v235 as u32), v45);
																v243 = and_r(v234, v242);
																v244 = any(&v243);
																if v244 {
																	'b62: {
																		v251 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v235 as u32)), R([vdupq_n_u32(0); 2]))), v243);
																		v252 = v251;
																		v255 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v235 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																		v260 = and_r(v255, eq64(and_r(shrv64(v224, and_r(lo::<2, 4>(cat_w(v251, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v261 = v260;
																		v262 = and_r(v243, v261);
																		v263 = any(&v262);
																		if v263 {
																			v266 = i53f83ac337f9aa0d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v262, a0, a1, v252, v224);
																			v267 = bsl_r(v262, v266, v260);
																			v270 = v267;
																			break 'b62;
																		} else {
																			v270 = v260;
																			break 'b62;
																		}
																	}
																	v271 = v270;
																	v272 = and_r(v243, v271);
																	v273 = bsl_r(v272, splat(if true { u32::MAX } else { 0 }), v236);
																	v274 = bic_r(v243, v187);
																	v275 = any(&v274);
																	if v275 {
																		v277 = v235.wrapping_add(1u32);
																		(v234, v235, v236) = (v274, v277, v273);
																		continue 'l42;
																	} else {
																		v239 = v273;
																		break 'b53;
																	}
																} else {
																	v239 = v236;
																	break 'b53;
																}
															} else {
																v239 = v236;
																break 'b53;
															}
														}
														(v280, v281, v282) = (v213, 0u32, splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v283 = any(&v280);
																if v283 {
																	v288 = clt_r(splat(v281 as u32), v45);
																	v289 = and_r(v280, v288);
																	v290 = any(&v289);
																	if v290 {
																		'b84: {
																			v297 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v281 as u32)), R([vdupq_n_u32(0); 2]))), v289);
																			v298 = v297;
																			v301 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v281 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v307 = orr_r(v301, ne64(and_r(shrv64(v224, and_r(lo::<2, 4>(cat_w(v297, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v308 = and_r(v289, v307);
																			v309 = bic_r(v289, v308);
																			v310 = bic_r(v309, v187);
																			v311 = any(&v310);
																			if v311 {
																				'b90: {
																					v314 = v239;
																					v315 = and_r(v310, v314);
																					v316 = any(&v315);
																					if v316 {
																						v323 = i53f83ac337f9aa0d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v315, a0, a1, v298, v224);
																						v325 = bsl_r(v315, ceq_r(v323, R([vdupq_n_u32(0); 2])), v239);
																						v328 = v325;
																						break 'b90;
																					} else {
																						v328 = v239;
																						break 'b90;
																					}
																				}
																				v329 = v328;
																				v330 = and_r(v310, v329);
																				v331 = orr_r(v308, v330);
																				v332 = bic_r(v310, v331);
																				v333 = bic_r(v332, v187);
																				v334 = any(&v333);
																				if v334 {
																					v336 = fla((cx.fp as u64).wrapping_add(13824), 4);
																					v337 = i907514ec1bc7ae68(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v333, a0, a1, v298, v224, v336);
																					v339 = cne_r(v337, splat(0u32 as u32));
																					v340 = and_r(v333, v339);
																					v341 = bsl_r(v340, splat(if true { u32::MAX } else { 0 }), v282);
																					v319 = v341;
																					break 'b84;
																				} else {
																					v319 = v282;
																					break 'b84;
																				}
																			} else {
																				v319 = v282;
																				break 'b84;
																			}
																		}
																		v320 = bic_r(v289, v187);
																		v321 = any(&v320);
																		if v321 {
																			v344 = v281.wrapping_add(1u32);
																			(v280, v281, v282) = (v320, v344, v319);
																			continue 'l58;
																		} else {
																			v285 = v319;
																			break 'b72;
																		}
																	} else {
																		v285 = v282;
																		break 'b72;
																	}
																} else {
																	v285 = v282;
																	break 'b72;
																}
															}
															if v214 {
																(v349, v350, v351, v352, v353, v354) = (v213, 0u32, v187, v188, v189, v190);
																'l85: loop {
																	v355 = any(&v349);
																	if v355 {
																		v358 = clt_r(splat(v350 as u32), v45);
																		v359 = and_r(v349, v358);
																		v360 = any(&v359);
																		if v360 {
																			'b108: {
																				v367 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v350 as u32)), R([vdupq_n_u32(0); 2]))), v359);
																				v368 = v367;
																				v371 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v350 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v372 = cat_w(v367, R([vdupq_n_u32(0); 2]));
																				v377 = orr_r(v371, ne64(and_r(shrv64(v224, and_r(lo::<2, 4>(v372), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v378 = and_r(v359, v377);
																				v379 = bic_r(v359, v378);
																				v380 = bic_r(v379, v351);
																				v381 = any(&v380);
																				if v381 {
																					'b111: {
																						v384 = v239;
																						v385 = and_r(v380, v384);
																						v386 = any(&v385);
																						if v386 {
																							v396 = i53f83ac337f9aa0d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v385, a0, a1, v368, v224);
																							v398 = bsl_r(v385, ceq_r(v396, R([vdupq_n_u32(0); 2])), v239);
																							v401 = v398;
																							break 'b111;
																						} else {
																							v401 = v239;
																							break 'b111;
																						}
																					}
																					v402 = v401;
																					v403 = and_r(v380, v402);
																					v404 = orr_r(v378, v403);
																					v405 = bic_r(v380, v404);
																					v406 = bic_r(v405, v351);
																					v407 = any(&v406);
																					if v407 {
																						'b122: {
																							v409 = v285;
																							v410 = and_r(v406, v409);
																							v411 = any(&v410);
																							if v411 {
																								v414 = fla((cx.fp as u64).wrapping_add(13824), 4);
																								v415 = i907514ec1bc7ae68(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v410, a0, a1, v368, v224, v414);
																								v417 = bsl_r(v410, ceq_r(v415, splat(0u32 as u32)), v285);
																								v420 = v417;
																								break 'b122;
																							} else {
																								v420 = v285;
																								break 'b122;
																							}
																						}
																						v421 = v420;
																						v422 = and_r(v406, v421);
																						v423 = orr_r(v404, v422);
																						v424 = bic_r(v406, v423);
																						v425 = bic_r(v424, v351);
																						v426 = any(&v425);
																						if v426 {
																							v428 = fla((cx.fp as u64).wrapping_add(14080), 48);
																							v429 = fla((cx.fp as u64).wrapping_add(28416), 48);
																							ie96c6b1657f627f0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v425, a0, a1, v368, v224, v429);
																							v431 = fla((cx.fp as u64).wrapping_add(30208), 48);
																							cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(28416), &v425, 48);
																							v433 = fla((cx.fp as u64).wrapping_add(15616), 48);
																							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(30208), &v425, 48);
																							cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(15616), &v425, 48);
																							v437 = ld_u64(((cx.fp as u64).wrapping_add(15616).wrapping_add(8u64)) as *const u8, iota(0), 48);
																							v439 = ld_u32(((cx.fp as u64).wrapping_add(15616).wrapping_add(44u64)) as *const u8, iota(0), 48);
																							v440 = bsl_w(v425, v437, v352);
																							v441 = bsl_r(v425, v439, v353);
																							v443 = ceq_r(v441, splat(0u32 as u32));
																							v444 = and_r(v425, v443);
																							v445 = bsl_r(v444, splat(if false { u32::MAX } else { 0 }), v354);
																							v446 = orr_r(v351, v444);
																							v447 = bic_r(v425, v423);
																							v448 = bic_r(v447, v446);
																							v449 = any(&v448);
																							if v449 {
																								'b129: {
																									v452 = fla((cx.fp as u64).wrapping_add(17152), 8);
																									v453 = i6b8bee3882f7dff8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v428, v208, v220);
																									{ let i = words2(iota(0)); stj_u64(v448, v453, |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v455 = fla((cx.fp as u64).wrapping_add(17408), 8);
																									v456 = ge64(splat64(4294967295u64 as u64), v220);
																									v459 = and_r(v456, ge64(splat64(4294967295u64 as u64), v440));
																									v460 = and_r(v448, v459);
																									v462 = shr64(mul64(v220, v440), (16u64 as u32) % 64);
																									v463 = bic_r(v448, v423);
																									v464 = bic_r(v463, v460);
																									v465 = any(&v464);
																									if v465 {
																										v469 = ge64(v220, v440);
																										v470 = bic_r(v464, v469);
																										v471 = bsl_w(v470, v440, v220);
																										v472 = bsl_w(v470, v220, v440);
																										v474 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v464, shr64(v471, (16u64 as u32) % 64), v472);
																										v475 = bsl_w(v464, v474, v462);
																										v478 = v475;
																										break 'b129;
																									} else {
																										v478 = v462;
																										break 'b129;
																									}
																								}
																								{ let i = words2(iota(0)); stj_u64(v448, v478, |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v480 = fla((cx.fp as u64).wrapping_add(17664), 8);
																								{ let i = words2(iota(0)); stj_u64(v448, orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v372), splat(63)))), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v484 = i79707a577ab219c4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, a0, a1, v480, v452, v455);
																								v486 = ceq_r(v484, R([vdupq_n_u32(0); 2]));
																								v487 = and_r(v448, v486);
																								v488 = bsl_r(v487, splat(if false { u32::MAX } else { 0 }), v445);
																								v489 = orr_r(v446, v487);
																								v490 = bic_r(v463, v489);
																								v491 = any(&v490);
																								if v491 {
																									v493 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																									v494 = i5cdabe541d874598(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v490, a3, a4, v45, v493);
																									v496 = add_r(a4, mul_r(splat(24u32 as u32), v494));
																									v497 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																									v499 = add64(a3, cat_w(v496, R([vdupq_n_u32(0); 2])));
																									v500 = lda_u64(v499, v490);
																									v502 = lt64(v497, v500);
																									v503 = and_r(v490, v502);
																									v504 = any(&v503);
																									if v504 {
																										v507 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																										sta_u64(v499, v503, v507);
																										v511 = add64(a3, cat_w(add_r(v496, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v512 = ld64n((cx.fp as u64).wrapping_add(17408) as u64);
																										sta_u64(v511, v503, v512);
																										v516 = add64(a3, cat_w(add_r(v496, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v517 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																										sta_u64(v516, v503, v517);
																										v522 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v494)), R([vdupq_n_u32(0); 2])));
																										sta_u32(v522, v503, orr_r(v186, splat(v350.wrapping_shl(16u32 as u32) as u32)));
																										(v389, v390, v391, v392) = (v489, v440, v441, v488);
																										break 'b108;
																									} else {
																										(v389, v390, v391, v392) = (v489, v440, v441, v488);
																										break 'b108;
																									}
																								} else {
																									(v389, v390, v391, v392) = (v489, v440, v441, v488);
																									break 'b108;
																								}
																							} else {
																								(v389, v390, v391, v392) = (v446, v440, v441, v445);
																								break 'b108;
																							}
																						} else {
																							(v389, v390, v391, v392) = (v351, v352, v353, v354);
																							break 'b108;
																						}
																					} else {
																						(v389, v390, v391, v392) = (v351, v352, v353, v354);
																						break 'b108;
																					}
																				} else {
																					(v389, v390, v391, v392) = (v351, v352, v353, v354);
																					break 'b108;
																				}
																			}
																			v393 = bic_r(v359, v389);
																			v394 = any(&v393);
																			if v394 {
																				v528 = v350.wrapping_add(1u32);
																				(v349, v350, v351, v352, v353, v354) = (v393, v528, v389, v390, v391, v392);
																				continue 'l85;
																			} else {
																				(v227, v228, v229, v230) = (v389, v390, v391, v392);
																				break 'b43;
																			}
																		} else {
																			(v227, v228, v229, v230) = (v351, v352, v353, v354);
																			break 'b43;
																		}
																	} else {
																		(v227, v228, v229, v230) = (v351, v352, v353, v354);
																		break 'b43;
																	}
																}
															} else {
																(v227, v228, v229, v230) = (v187, v188, v189, v190);
																break 'b43;
															}
														}
													}
												} else {
													(v227, v228, v229, v230) = (v187, v188, v189, v190);
													break 'b43;
												}
											}
											v231 = bic_r(v200, v227);
											v232 = any(&v231);
											if v232 {
												v531 = add_r(v186, splat(1u32 as u32));
												(v185, v186, v187, v188, v189, v190) = (v231, v531, v227, v228, v229, v230);
												continue 'l32;
											} else {
												(v193, v194) = (v227, v230);
												break 'b37;
											}
										} else {
											(v193, v194) = (v187, v190);
											break 'b37;
										}
									} else {
										(v193, v194) = (v187, v190);
										break 'b37;
									}
								}
								v195 = bic_r(v138, v193);
								v196 = any(&v195);
								if v196 {
									v534 = sub_r(v119, splat(1u32 as u32));
									v539 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v534)), R([vdupq_n_u32(0); 2]))), v195);
									v541 = eq64(v539, splat64(18446744073709551615u64 as u64));
									v542 = and_r(v195, v541);
									v543 = bsl_r(v542, splat(if false { u32::MAX } else { 0 }), v194);
									v544 = orr_r(v193, v542);
									v545 = bic_r(v195, v544);
									v546 = any(&v545);
									if v546 {
										(v551, v552, v553) = (v545, v534, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v554 = any(&v551);
												if v554 {
													v561 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v552)), R([vdupq_n_u32(0); 2])));
													v562 = lda_u32(v561, v551);
													v564 = cne_r(v562, splat(4294967295u32 as u32));
													v565 = and_r(v551, v564);
													v566 = any(&v565);
													if v566 {
														v570 = bsl_r(v565, add_r(v553, splat(1u32 as u32)), v553);
														v571 = bic_r(v565, v544);
														v572 = any(&v571);
														if v572 {
															v575 = lda_u32(v561, v571);
															v576 = and_r(v575, splat(65535u32 as u32));
															(v551, v552, v553) = (v571, v576, v570);
															continue 'l50;
														} else {
															v556 = v570;
															break 'b61;
														}
													} else {
														v556 = v553;
														break 'b61;
													}
												} else {
													v556 = v553;
													break 'b61;
												}
											}
											(v579, v580, v581, v582) = (v545, v534, v556, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v583 = any(&v579);
													if v583 {
														v590 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v580)), R([vdupq_n_u32(0); 2])));
														v591 = lda_u32(v590, v579);
														v593 = cne_r(v591, splat(4294967295u32 as u32));
														v594 = and_r(v579, v593);
														v595 = any(&v594);
														if v595 {
															v598 = add_r(a4, splat(114688u32 as u32));
															v599 = lda_u32(v590, v594);
															v604 = lda_u8(add64(a3, cat_w(add_r(v598, R(core::array::from_fn(|r| vshlq_u32(v599.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v594);
															v606 = bsl_r(v594, sub_r(v581, splat(1u32 as u32)), v581);
															v608 = lda_u32(add64(a1, splat64(56u64 as u64)), v594);
															sta_u8(add64(a5, cat_w(add_r(add_r(v608, splat(24u32 as u32)), v606), R([vdupq_n_u32(0); 2]))), v594, v604);
															v617 = bsl_w(v594, orr_r(v582, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v604, R([vdupq_n_u32(0); 2]))), splat(63)))), v582);
															v618 = bic_r(v594, v544);
															v619 = any(&v618);
															if v619 {
																v622 = lda_u32(v590, v618);
																v623 = and_r(v622, splat(65535u32 as u32));
																(v579, v580, v581, v582) = (v618, v623, v606, v617);
																continue 'l67;
															} else {
																v585 = v617;
																break 'b81;
															}
														} else {
															v585 = v582;
															break 'b81;
														}
													} else {
														v585 = v582;
														break 'b81;
													}
												}
												'b96: {
													if v546 {
														(v626, v627) = (0u32, v556);
														'l95: loop {
															'b105: {
																v628 = (v626 as u64);
																v632 = eq64(and_r(shr64(v585, (v628 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v633 = and_r(v545, v632);
																v634 = any(&v633);
																if v634 {
																	v641 = lda_u32(add64(a1, splat64(56u64 as u64)), v633);
																	v645 = add64(a5, cat_w(add_r(add_r(v641, splat(24u32 as u32)), v627), R([vdupq_n_u32(0); 2])));
																	sta_u8(v645, v633, splat(((v626 as u8)) as u32));
																	v649 = bsl_r(v633, add_r(v627, splat(1u32 as u32)), v627);
																	v652 = v649;
																	break 'b105;
																} else {
																	v652 = v627;
																	break 'b105;
																}
															}
															if v546 {
																v654 = v626.wrapping_add(1u32);
																if v546 {
																	if ((v654 < 64u32)) {
																		(v626, v627) = (v654, v652);
																		continue 'l95;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
													} else {
														break 'b96;
													}
												}
												v636 = bsl_r(v545, splat(if true { u32::MAX } else { 0 }), v543);
												v117 = v636;
												break 'b14;
											}
										}
									} else {
										v117 = v543;
										break 'b14;
									}
								} else {
									v117 = v194;
									break 'b14;
								}
							}
						} else {
							v117 = v136;
							break 'b14;
						}
					}
				} else {
					v117 = v111;
					break 'b14;
				}
			} else {
				v117 = v46;
				break 'b14;
			}
		}
		return v117;
	}
}

/// `key_ix`, called.
pub(super) unsafe fn i01d31af3955494bf(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: u32;
	let mut v38: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: i32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	'b5: {
		v1 = k;
		v14 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v15 = cge_r(splat(a2 as u32), v14);
		v16 = v15;
		v17 = and_r(v1, v16);
		v18 = add64(a1, splat64(4u64 as u64));
		v19 = lda_u32(v18, v17);
		v22 = and_r(v15, clt_r(splat(a2 as u32), v19));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			'b8: {
				v27 = lda_u32(v18, v24);
				v29 = clt_r(splat(a2 as u32), v27);
				v30 = bic_r(v24, v29);
				v31 = lda_u32(v18, v30);
				v33 = bsl_r(v30, sub_r(splat(a2 as u32), v31), splat(a2 as u32));
				v35 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if v25 {
					if ((0u32 < v35)) {
						(v40, v41, v42, v43, v44) = (v24, 0u32, v33, splat(4294967295u32 as u32), v23);
						'l9: loop {
							v49 = (((base_on(&v40, (a0.wrapping_add(((64u32.wrapping_add(v41.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v50 = lda_u32(v18, v40);
							v52 = clt_r(splat(a2 as u32), v50);
							v53 = bic_r(v40, v52);
							v55 = (((v49 == 8u32)) as i32);
							v60 = cne_r(bsl_r(v53, splat(((((((v49 & 1u32)) != 0u32)) as i32)) as u32), splat(v55 as u32)), R([vdupq_n_u32(0); 2]));
							v61 = v60;
							v62 = and_r(v40, v61);
							v64 = bsl_r(v62, sub_r(v42, splat(1u32 as u32)), v42);
							v67 = bsl_r(v62, ceq_r(v42, splat(0u32 as u32)), v60);
							v68 = and_r(v40, v67);
							v69 = bsl_r(v68, splat(v41 as u32), v43);
							v70 = orr_r(v44, v68);
							v71 = bic_r(v40, v70);
							v72 = any(&v71);
							if v72 {
								v84 = v41.wrapping_add(1u32);
								if v72 {
									if ((v84 < v35)) {
										(v40, v41, v42, v43, v44) = (v71, v84, v64, v69, v70);
										continue 'l9;
									} else {
										(v74, v75) = (v70, v69);
										break 'b8;
									}
								} else {
									(v74, v75) = (v70, v69);
									break 'b8;
								}
							} else {
								(v74, v75) = (v70, v69);
								break 'b8;
							}
						}
					} else {
						(v74, v75) = (v23, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v74, v75) = (v23, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v76 = bic_r(v24, v74);
			v77 = bsl_r(v76, splat(4294967295u32 as u32), v75);
			v38 = v77;
			break 'b5;
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v38;
}

/// `ch_measure`, called.
pub(super) unsafe fn i020f09902d4ad3ca(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v5: R<2>;
	let mut v16: R<2>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v196: i64;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v193: R<2>;
	v5 = k;
	v16 = R([vdupq_n_u32(0); 2]);
	v28 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), a2));
	v30 = add64(a1, cat_w(v28, R([vdupq_n_u32(0); 2])));
	sta_u32(v30, v5, splat(0u32 as u32));
	v34 = add64(a1, cat_w(add_r(v28, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v34, v5, splat(0u32 as u32));
	v38 = add64(a1, cat_w(add_r(v28, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v38, v5, splat(0u32 as u32));
	v42 = add64(a1, cat_w(add_r(v28, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v42, v5, splat(0u32 as u32));
	v44 = ib8de528be20ba09b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v5, a0, a2);
	v46 = ceq_r(v44, splat(4294967295u32 as u32));
	v47 = and_r(v5, v46);
	v48 = bic_r(v5, v47);
	v49 = any(&v48);
	if v49 {
		v51 = add64(a0, splat64(176u64 as u64));
		v52 = lda_u32(v51, v48);
		v53 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, v52, a2, splat(0u32 as u32));
		v54 = lda_u32(v51, v48);
		v55 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, v54, a2, splat(1u32 as u32));
		v56 = iad5d83d4b80955dc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, a1, v53, v55);
		v57 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, v53, v55, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
		(v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v48, v57, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v70 = any(&v60);
				if v70 {
					v79 = cne_r(v61, splat(4294967295u32 as u32));
					v80 = and_r(v60, v79);
					v81 = any(&v80);
					if v81 {
						'b15: {
							v84 = add64(a0, splat64(180u64 as u64));
							v85 = lda_u32(v84, v80);
							v86 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v80, a0, v85, v61, splat(2u32 as u32));
							v87 = bsl_w(v80, v86, v62);
							v88 = lda_u32(v84, v80);
							v89 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v80, a0, v88, v61, splat(3u32 as u32));
							v90 = bsl_w(v80, v89, v63);
							v91 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v64);
							v92 = i50c39435c4c91ae1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v80, a0, v53, v55, v87, v90);
							v94 = bsl_r(v80, add_r(v65, splat(1u32 as u32)), v65);
							v95 = cgt_r(v92, splat(16u32 as u32));
							v98 = and_r(v95, ceq_r(v66, splat(0u32 as u32)));
							v99 = and_r(v80, v98);
							v100 = bsl_r(v99, splat(2u32 as u32), v66);
							v101 = lda_u32(v84, v80);
							v102 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v80, a0, v101, v61, splat(4u32 as u32));
							v104 = lda_u32(add64(a1, splat64(440u64 as u64)), v80);
							v107 = eq64(v102, cat_w(v104, R([vdupq_n_u32(0); 2])));
							v108 = and_r(v80, v107);
							v109 = any(&v108);
							if v109 {
								'b18: {
									v112 = lda_u32(v84, v108);
									v113 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v108, a0, v112, v61, splat(5u32 as u32));
									v115 = ceq_r(v92, splat(0u32 as u32));
									v116 = bic_r(v108, v115);
									v119 = iddebb871bae1fab9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v108, a1, v113, bsl_r(v116, sub_r(v92, splat(1u32 as u32)), splat(0u32 as u32)));
									v121 = cne_r(v119, splat(4294967295u32 as u32));
									v122 = and_r(v108, v121);
									v123 = bic_r(v108, v121);
									v124 = any(&v122);
									if v124 {
										v134 = ie246db730f939a36(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v122, a1, v119);
										v136 = cgt_r(v134, v92);
										v137 = bic_r(v122, v136);
										v140 = bsl_r(v122, add_r(v67, bsl_r(v137, v92, v134)), v67);
										v143 = v140;
										break 'b18;
									} else {
										v143 = v67;
										break 'b18;
									}
								}
								v145 = ceq_r(v100, splat(0u32 as u32));
								v146 = and_r(v123, v145);
								v147 = bsl_r(v146, splat(10u32 as u32), v100);
								(v127, v128, v129) = (v108, v143, v147);
								break 'b15;
							} else {
								(v127, v128, v129) = (v16, v67, v100);
								break 'b15;
							}
						}
						'b24: {
							v130 = bic_r(v80, v127);
							v131 = bic_r(v130, v47);
							v132 = any(&v131);
							if v132 {
								v150 = bsl_r(v131, add_r(v128, v92), v128);
								v151 = lda_u32(v84, v131);
								v152 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v131, a0, v151, v61, splat(4u32 as u32));
								v154 = lda_u32(add64(a1, splat64(436u64 as u64)), v131);
								v157 = eq64(v152, cat_w(v154, R([vdupq_n_u32(0); 2])));
								v158 = and_r(v131, v157);
								v159 = orr_r(v127, v158);
								v160 = bic_r(v131, v159);
								v161 = bic_r(v160, v47);
								v162 = any(&v161);
								if v162 {
									v173 = bsl_r(v161, add_r(v68, splat(1u32 as u32)), v68);
									v174 = lda_u32(v84, v161);
									v175 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v161, a0, v174, v61, splat(5u32 as u32));
									v176 = i068f0b70d8ae3707(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v161, a1, v175, v92);
									v178 = ceq_r(v176, splat(4294967295u32 as u32));
									v179 = and_r(v161, v178);
									v180 = bic_r(v161, v178);
									v182 = bsl_r(v179, add_r(v69, splat(1u32 as u32)), v69);
									v183 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
									v185 = and_r(v183, cne_r(v176, splat(6u32 as u32)));
									v188 = and_r(v185, ceq_r(v129, splat(0u32 as u32)));
									v189 = and_r(v180, v188);
									v190 = bsl_r(v189, splat(3u32 as u32), v129);
									(v165, v166, v167, v168) = (v190, v150, v173, v182);
									break 'b24;
								} else {
									(v165, v166, v167, v168) = (v129, v150, v68, v69);
									break 'b24;
								}
							} else {
								(v165, v166, v167, v168) = (v129, v128, v68, v69);
								break 'b24;
							}
						}
						v169 = bic_r(v80, v47);
						v170 = any(&v169);
						if v170 {
							v193 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v169, a0, v53, v55, v91, v87, v90);
							(v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v169, v193, v87, v90, v91, v94, v165, v166, v167, v168);
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76) = (v94, v165, v166, v167, v168);
							break 'b8;
						}
					} else {
						(v72, v73, v74, v75, v76) = (v65, v66, v67, v68, v69);
						break 'b8;
					}
				} else {
					(v72, v73, v74, v75, v76) = (v65, v66, v67, v68, v69);
					break 'b8;
				}
			}
			if v49 {
				'b21: {
					v196 = ((-1i64 as i32) as i64);
					v197 = i50c39435c4c91ae1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, v53, v55, splat64(v196 as u64), splat64(v196 as u64));
					v199 = cgt_r(v72, splat(64u32 as u32));
					v200 = and_r(v48, v199);
					v201 = bic_r(v48, v199);
					v202 = bsl_r(v200, splat(1u32 as u32), v73);
					v203 = cgt_r(v197, splat(16u32 as u32));
					v206 = and_r(v203, ceq_r(v202, splat(0u32 as u32)));
					v207 = and_r(v201, v206);
					v208 = bsl_r(v207, splat(2u32 as u32), v202);
					v210 = cne_r(v208, splat(0u32 as u32));
					v211 = and_r(v48, v210);
					v212 = any(&v211);
					if v212 {
						sta_u32(v42, v211, v208);
						v216 = orr_r(v47, v211);
						v219 = v216;
						break 'b21;
					} else {
						v219 = v47;
						break 'b21;
					}
				}
				v220 = bic_r(v48, v219);
				v221 = any(&v220);
				if v221 {
					v223 = v56;
					v224 = bic_r(v220, v223);
					v226 = add_r(v72, bsl_r(v224, splat(1u32 as u32), splat(0u32 as u32)));
					v229 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v226, splat(1u32 as u32))));
					sta_u32(v30, v220, add_r(v229, mul_r(splat(4u32 as u32), add_r(v74, v197))));
					sta_u32(v34, v220, bsl_r(v224, add_r(splat(2u32 as u32), v75), splat(1u32 as u32)));
					sta_u32(v38, v220, orr_r(v226, R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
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

/// `wv_ends_here`, called.
pub(super) unsafe fn i02122780d1020fc4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `merge_open`'s chunk of every lane.
pub(super) unsafe fn i021493c893a2d98c(cx: Cx) {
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
	icb16468765ac60be(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_rowsout_inner`, called.
pub(super) unsafe fn i02164b0d16e94c70(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v192: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v218: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(82432);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v116 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, v56, v70, v73, true);
				v118 = fla((cx.fp as u64).wrapping_add(85504), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(85504), &v103, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v103, 216);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(68608), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(68608), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v103, 64);
				v134 = (((v126 as u64)) as *const u32).read_unaligned();
				v135 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, v56, v134);
				v136 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v138 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, v56, v138);
				v140 = fla((cx.fp as u64).wrapping_add(65536), 64);
				cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v142 = ld_u64(((cx.fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v103);
				v145 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i49ce6c95d7eabc51(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, splat64(v139 as u64), v115, v144);
				v147 = fla((cx.fp as u64).wrapping_add(79360), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(79360), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v151 = ld_u64(((cx.fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v153 = lda_u32(add64(v151, splat64(0u64 as u64)), v103);
				v155 = clt_r(v84, v153);
				v156 = and_r(v103, v155);
				v157 = any(&v156);
				if v157 {
					i9c976741e110402a(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v156, v115, v125, v84);
					i74d81f0e10ac4b8a(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v156, v115, v125, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v164 = fla((cx.fp as u64).wrapping_add(44800), 20);
				ica776da5b59f3a74(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, v115);
				v166 = fla((cx.fp as u64).wrapping_add(75264), 20);
				cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(75264), &v103, 20);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 20);
				v169 = fla((cx.fp as u64).wrapping_add(45568), 20);
				ica776da5b59f3a74(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(75264), &v103, 20);
				v173 = ld_u32(((cx.fp as u64).wrapping_add(45568).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v174 = add_r(v168, v173);
				cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v176 = ld_u64(((cx.fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v178 = lda_u32(add64(v176, splat64(4u64 as u64)), v103);
				v181 = clt_r(v84, mul_r(v174, v178));
				v182 = and_r(v103, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((cx.fp as u64).wrapping_add(46336), 288);
					id8cd9be3edb42d58(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v182, v115, splat64(v135 as u64));
					v187 = fla((cx.fp as u64).wrapping_add(90624), 288);
					cpyb((cx.fp as u64).wrapping_add(46336), (cx.fp as u64).wrapping_add(90624), &v182, 288);
					i31b3e4a98d4d9ac9(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v182, splat64(v135 as u64), v136, v185, v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v192 = iea22d3136f54a87d(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v103, v122);
			cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(33792), &v103, 64);
			v194 = ld_u64(((cx.fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
			v196 = lda_u32(add64(v194, splat64(4u64 as u64)), v103);
			v199 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v196, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v201, v202) = (v103, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v203 = any(&v201);
					if v203 {
						v212 = clt_r(v202, v199);
						v213 = and_r(v201, v212);
						v214 = any(&v213);
						if v214 {
							v218 = bsl_r(v213, mul_r(v202, splat(2u32 as u32)), v202);
							(v201, v202) = (v213, v218);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v207 = clt_r(v84, mul_r(v192, v202));
				v208 = and_r(v103, v207);
				v209 = any(&v208);
				if v209 {
					v221 = fla((cx.fp as u64).wrapping_add(55552), 288);
					id8cd9be3edb42d58(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v208, v115, splat64(v135 as u64));
					v223 = fla((cx.fp as u64).wrapping_add(90624), 288);
					cpyb((cx.fp as u64).wrapping_add(55552), (cx.fp as u64).wrapping_add(90624), &v208, 288);
					i545e83e3451053c8(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v208, v115, splat64(v135 as u64), v221, v84);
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

/// `consolidate_header_items`'s chunk of every lane.
pub(super) unsafe fn i026144b4e5a52e51(cx: Cx) {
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
	i8b5fa5e819c5837c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_size_items`'s chunk of every lane.
pub(super) unsafe fn i02a26041fd7cb3a7(cx: Cx) {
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
	i8ab52c68303cff0f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_arg`, called.
pub(super) unsafe fn i02a47badb9b6716c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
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
			v21 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v22 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v23 = fla((cx.fp as u64).wrapping_add(51456), 368);
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v17 as u32));
			v25 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v28 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words2(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words2(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words2(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v41 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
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
								v62 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v58, a0, v17, v46, 2u32);
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v65, a0, v17, v46, 3u32);
									v71 = bsl_r(v65, eq64(v69, a4), v63);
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
									v79 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v76, a0, v17, v46, 4u32);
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
									v89 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v86, a0, v17, v46, 5u32);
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
								v100 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v97, v21);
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

/// `wv_adder`, called.
pub(super) unsafe fn i02ae3adb8dac986b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v32: R<2>;
	let mut v55: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, 0u32, splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(splat(v25 as u32), v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn i02f77331341129cf(cx: Cx) {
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
	i451afcd367ee822c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `change_rows_change`'s chunk of every lane.
pub(super) unsafe fn i0318208a0db8806a(cx: Cx) {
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
	ibb4fc86907436904(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_ranges_inner`, called.
pub(super) unsafe fn i032515a04a879dc7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	v6 = k;
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(82432);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia45dc6882e711f5e(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v6, a5, a3, a27);
	v56 = ceq_r(v54, splat(4294967295u32 as u32));
	v57 = and_r(v6, v56);
	v58 = bic_r(v6, v57);
	v59 = any(&v58);
	if v59 {
		'b5: {
			v61 = (words2(v54)[first(&v58) & 7] as u32);
			v62 = i1742a06651263f0e(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v58, a5, a3, v61);
			v64 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
			v65 = mul_r(v54, v64);
			v68 = add64(splat64(a1 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v70 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
			v73 = add64(splat64(a2 as u64), cat_w(mul_r(v54, v70), R([vdupq_n_u32(0); 2])));
			v77 = mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v79 = mul64(cat_w(v77, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v80 = add64(splat64(a4 as u64), v79);
			v81 = add64(splat64(a5 as u64), v79);
			v84 = add_r(mul_r(sub_r(splat(a27 as u32), v62), splat(8u32 as u32)), a28);
			v85 = lda_u32(a3, v58);
			v90 = lda_u32(add64(v80, mul64(cat_w(add_r(splat(0u32 as u32), v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
			v91 = cge_r(v84, v90);
			v92 = v91;
			v93 = bic_r(v58, v92);
			v94 = any(&v93);
			if v94 {
				v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v77), 4);
				v99 = cne_r(v98, splat(0u32 as u32));
				v100 = v99;
				v101 = bic_r(v93, v100);
				v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v77), 4);
				v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
				v109 = v106;
				break 'b5;
			} else {
				v109 = v91;
				break 'b5;
			}
		}
		v110 = v109;
		v111 = and_r(v58, v110);
		v112 = orr_r(v57, v111);
		v113 = bic_r(v58, v112);
		v114 = any(&v113);
		if v114 {
			'b10: {
				v116 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v117 = fla((cx.fp as u64).wrapping_add(26880), 216);
				v118 = (l64(v68)[first(&v113) & 7] as u64);
				v119 = (l64(v73)[first(&v113) & 7] as u64);
				i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v48, v118, v119, false);
				v121 = fla((cx.fp as u64).wrapping_add(85504), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(85504), &v113, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v113, 216);
				v125 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v126 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v127 = add64(v68, splat64(4u64 as u64));
				v128 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v113, v65), 4);
				v129 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v48, v128);
				v130 = fla((cx.fp as u64).wrapping_add(35840), 64);
				v131 = (l64(v129)[first(&v113) & 7] as u64);
				v133 = eq64(v129, splat64(v131 as u64));
				v134 = bic_r(v113, v133);
				v135 = any(&v134);
				if v135 {
					i733eb910f36ffe1b(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v129, v125);
					v139 = fla((cx.fp as u64).wrapping_add(68608), 64);
					cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(68608), &v113, 64);
					break 'b10;
				} else {
					i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v131, v125);
					v143 = fla((cx.fp as u64).wrapping_add(68608), 64);
					cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(68608), &v113, 64);
					break 'b10;
				}
			}
			'b13: {
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v113, 64);
				v148 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v149 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v113, v65), 4);
				v150 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v48, v149);
				v151 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v153 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v113, v65), 4);
				v154 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v48, v153);
				v155 = fla((cx.fp as u64).wrapping_add(65536), 64);
				cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(33792), &v113, 64);
				v157 = ld_u64(((cx.fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v159 = lda_u32(add64(v157, splat64(4u64 as u64)), v113);
				v160 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i49ce6c95d7eabc51(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v154, v116, v159);
				v162 = fla((cx.fp as u64).wrapping_add(79360), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(79360), &v113, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v113, 104);
				v166 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v169 = fla((cx.fp as u64).wrapping_add(65536), 216);
				cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(19968), &v113, 216);
				v171 = fla((cx.fp as u64).wrapping_add(65720), 216);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(65720)) as *const u8, iota(0), 216);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v113);
				v177 = clt_r(v84, add_r(v174, splat(8u32 as u32)));
				v178 = and_r(v113, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(44800), 288);
					ie14b6d86d1afe416(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v178, v116, v150);
					v183 = fla((cx.fp as u64).wrapping_add(90624), 288);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(90624), &v178, 288);
					i1679e4e3b5873743(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v178, v150, v151, v181, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(54016), 20);
			ica776da5b59f3a74(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v116);
			v190 = fla((cx.fp as u64).wrapping_add(75264), 20);
			cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(75264), &v113, 20);
			v192 = ld_u32(((cx.fp as u64).wrapping_add(54016)) as *const u8, iota(0), 20);
			v193 = fla((cx.fp as u64).wrapping_add(54784), 20);
			ica776da5b59f3a74(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v113, v116);
			cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(75264), &v113, 20);
			v197 = ld_u32(((cx.fp as u64).wrapping_add(54784).wrapping_add(8u64)) as *const u8, iota(0), 20);
			v198 = add_r(v192, v197);
			cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(33792), &v113, 64);
			v200 = ld_u64(((cx.fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
			v202 = lda_u32(add64(v200, splat64(4u64 as u64)), v113);
			v205 = clt_r(v84, mul_r(v198, v202));
			v206 = and_r(v113, v205);
			v207 = any(&v206);
			if v207 {
				v209 = fla((cx.fp as u64).wrapping_add(55552), 288);
				id8cd9be3edb42d58(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v206, v116, v150);
				v211 = fla((cx.fp as u64).wrapping_add(90624), 288);
				cpyb((cx.fp as u64).wrapping_add(55552), (cx.fp as u64).wrapping_add(90624), &v206, 288);
				v214 = lda_u32(add64(v148, splat64(36u64 as u64)), v206);
				v216 = cne_r(v214, splat(0u32 as u32));
				v217 = bic_r(v206, v216);
				i5d38675b26b9adcd(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v206, v150, v151, v209, bsl_r(v217, v166, v168), v84);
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

/// `wave_retract_write`'s chunk of every lane.
pub(super) unsafe fn i035f65a9a430a8b1(cx: Cx) {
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
	i409c23276cb4078d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, splat64(v5 as u64), v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

