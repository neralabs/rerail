//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_search`, called.
pub(super) unsafe fn i4d0564c0f1136fc4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v14: R<2>;
	let mut v19: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v121: bool;
	let mut v94: R<4>;
	let mut v98: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v102: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v201: R<2>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v216: R<4>;
	let mut v220: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v540: R<2>;
	let mut v545: R<4>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v231: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v233: R<2>;
	let mut v537: R<2>;
	let mut v560: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v567: R<4>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v562: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v278: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v280: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v590: bool;
	let mut v272: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v597: R<4>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v592: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v314: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v624: R<4>;
	let mut v625: R<2>;
	let mut v626: bool;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v349: bool;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v634: u32;
	let mut v635: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v340: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v636: u64;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v644: R<2>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v649: R<2>;
	let mut v653: R<4>;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v662: u32;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v533: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v422: u64;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: u64;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v435: R<4>;
	let mut v439: R<4>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v482: R<4>;
	let mut v484: R<4>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v497: R<4>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v511: R<4>;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v526: R<4>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v33, v34, v35, v36, v37) = (v6, splat(0u32 as u32), v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v47 = lda_u32(add64(a1, splat64(52u64 as u64)), v33);
				v49 = clt_r(v34, v47);
				v50 = and_r(v33, v49);
				v51 = any(&v50);
				if v51 {
					'b11: {
						v57 = ne64(and_r(shrv64(a2, and_r(lo::<2, 4>(cat_w(v34, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v58 = v57;
						v59 = bic_r(v50, v58);
						v60 = any(&v59);
						if v60 {
							v63 = i34ac2c1bb3d0fc26(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v59, a0, a1, v34);
							v65 = bsl_r(v59, ceq_r(v63, R([vdupq_n_u32(0); 2])), v57);
							v68 = v65;
							break 'b11;
						} else {
							v68 = v57;
							break 'b11;
						}
					}
					'b20: {
						v69 = v68;
						v70 = and_r(v50, v69);
						v71 = bic_r(v50, v70);
						v72 = bic_r(v71, v35);
						v73 = any(&v72);
						if v73 {
							v76 = ceq_r(v36, splat(12u32 as u32));
							v77 = and_r(v72, v76);
							v78 = bsl_r(v77, splat(if false { u32::MAX } else { 0 }), v37);
							v79 = orr_r(v35, v77);
							v80 = bic_r(v72, v70);
							v81 = bic_r(v80, v79);
							v82 = any(&v81);
							if v82 {
								v94 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v36), R([vdupq_n_u32(0); 2])));
								sta_u8(v94, v81, and_r(v34, splat(0xff)));
								v98 = bsl_r(v81, add_r(v36, splat(1u32 as u32)), v36);
								(v85, v86, v87) = (v79, v98, v78);
								break 'b20;
							} else {
								(v85, v86, v87) = (v79, v36, v78);
								break 'b20;
							}
						} else {
							(v85, v86, v87) = (v35, v36, v37);
							break 'b20;
						}
					}
					v88 = bic_r(v50, v85);
					v89 = any(&v88);
					if v89 {
						v102 = bsl_r(v88, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34, v35, v36, v37) = (v88, v102, v85, v86, v87);
						continue 'l1;
					} else {
						(v40, v41, v42) = (v85, v86, v87);
						break 'b6;
					}
				} else {
					(v40, v41, v42) = (v35, v36, v37);
					break 'b6;
				}
			} else {
				(v40, v41, v42) = (v35, v36, v37);
				break 'b6;
			}
		}
		'b14: {
			v43 = bic_r(v6, v40);
			v44 = any(&v43);
			if v44 {
				v106 = clt_r(v41, splat(2u32 as u32));
				v107 = and_r(v43, v106);
				v108 = bsl_r(v107, splat(if false { u32::MAX } else { 0 }), v42);
				v109 = orr_r(v40, v107);
				v110 = bic_r(v43, v109);
				v111 = any(&v110);
				if v111 {
					v116 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v41.0[r], vdupq_n_u32(31))))));
					(v119, v120) = (v110, splat(0u32 as u32));
					'l17: loop {
						'b27: {
							v121 = any(&v119);
							if v121 {
								v139 = clt_r(v120, v116);
								v140 = and_r(v119, v139);
								v141 = any(&v140);
								if v141 {
									sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v120)), R([vdupq_n_u32(0); 2]))), v140, splat64(18446744073709551615u64 as u64));
									v149 = bic_r(v140, v109);
									v150 = any(&v149);
									if v150 {
										v154 = bsl_r(v149, add_r(v120, splat(1u32 as u32)), v120);
										(v119, v120) = (v149, v154);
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
						v123 = fla((cx.fp as u64).wrapping_add(10496), 8);
						{ let i = words2(iota(0)); stj_u64(v110, a2, |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v125 = fla((cx.fp as u64).wrapping_add(10752), 8);
						{ let i = words2(iota(0)); stj_u64(v110, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v127 = fla((cx.fp as u64).wrapping_add(11008), 8);
						{ let i = words2(iota(0)); stj_u64(v110, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v129 = i5153b008fb001271(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v110, a0, a1, v123, v125, v127);
						v131 = ceq_r(v129, R([vdupq_n_u32(0); 2]));
						v132 = and_r(v110, v131);
						v133 = bsl_r(v132, splat(if false { u32::MAX } else { 0 }), v108);
						v134 = orr_r(v109, v132);
						v135 = bic_r(v110, v134);
						v136 = any(&v135);
						if v136 {
							v157 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							v158 = i0df300af06ea92b1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v135, a3, a4, v41, v157);
							v160 = add_r(a4, mul_r(splat(24u32 as u32), v158));
							v162 = add64(a3, cat_w(v160, R([vdupq_n_u32(0); 2])));
							v163 = ld64n((cx.fp as u64).wrapping_add(10752) as u64);
							sta_u64(v162, v135, v163);
							v167 = add64(a3, cat_w(add_r(v160, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
							v168 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
							sta_u64(v167, v135, v168);
							v172 = add64(a3, cat_w(add_r(v160, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
							v173 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							sta_u64(v172, v135, v173);
							v175 = add_r(a4, splat(98304u32 as u32));
							sta_u32(add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v158)), R([vdupq_n_u32(0); 2]))), v135, splat(4294967295u32 as u32));
							(v183, v184, v185, v186) = (v135, v158, v134, v133);
							'l32: loop {
								'b37: {
									v187 = any(&v183);
									if v187 {
										v195 = clt_r(v184, v116);
										v196 = and_r(v183, v195);
										v197 = any(&v196);
										if v197 {
											'b43: {
												v201 = add_r(a4, mul_r(splat(24u32 as u32), v184));
												v204 = lda_u64(add64(a3, cat_w(v201, R([vdupq_n_u32(0); 2]))), v196);
												v206 = eq64(v204, splat64(18446744073709551615u64 as u64));
												v207 = and_r(v196, v206);
												v208 = bic_r(v196, v207);
												v209 = bic_r(v208, v185);
												v210 = any(&v209);
												if v210 {
													v216 = lda_u64(add64(a3, cat_w(add_r(v201, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v209);
													v220 = lda_u64(add64(a3, cat_w(add_r(v201, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v209);
													(v228, v229, v230) = (v209, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v231 = any(&v228);
															if v231 {
																v236 = clt_r(v229, v41);
																v237 = and_r(v228, v236);
																v238 = any(&v237);
																if v238 {
																	'b62: {
																		v245 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v229), R([vdupq_n_u32(0); 2]))), v237);
																		v246 = v245;
																		v249 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v229.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																		v254 = and_r(v249, eq64(and_r(shrv64(v220, and_r(lo::<2, 4>(cat_w(v245, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v255 = v254;
																		v256 = and_r(v237, v255);
																		v257 = any(&v256);
																		if v257 {
																			v260 = i281b6e42bc39eff7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v256, a0, a1, v246, v220);
																			v261 = bsl_r(v256, v260, v254);
																			v264 = v261;
																			break 'b62;
																		} else {
																			v264 = v254;
																			break 'b62;
																		}
																	}
																	v265 = v264;
																	v266 = and_r(v237, v265);
																	v267 = bsl_r(v266, splat(if true { u32::MAX } else { 0 }), v230);
																	v268 = bic_r(v237, v185);
																	v269 = any(&v268);
																	if v269 {
																		v272 = bsl_r(v268, add_r(v229, splat(1u32 as u32)), v229);
																		(v228, v229, v230) = (v268, v272, v267);
																		continue 'l42;
																	} else {
																		v233 = v267;
																		break 'b53;
																	}
																} else {
																	v233 = v230;
																	break 'b53;
																}
															} else {
																v233 = v230;
																break 'b53;
															}
														}
														(v275, v276, v277) = (v209, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v278 = any(&v275);
																if v278 {
																	v283 = clt_r(v276, v41);
																	v284 = and_r(v275, v283);
																	v285 = any(&v284);
																	if v285 {
																		'b84: {
																			v292 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v276), R([vdupq_n_u32(0); 2]))), v284);
																			v293 = v292;
																			v296 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v276.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v302 = orr_r(v296, ne64(and_r(shrv64(v220, and_r(lo::<2, 4>(cat_w(v292, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v303 = and_r(v284, v302);
																			v304 = bic_r(v284, v303);
																			v305 = bic_r(v304, v185);
																			v306 = any(&v305);
																			if v306 {
																				'b90: {
																					v309 = v233;
																					v310 = and_r(v305, v309);
																					v311 = any(&v310);
																					if v311 {
																						v318 = i281b6e42bc39eff7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v310, a0, a1, v293, v220);
																						v320 = bsl_r(v310, ceq_r(v318, R([vdupq_n_u32(0); 2])), v233);
																						v323 = v320;
																						break 'b90;
																					} else {
																						v323 = v233;
																						break 'b90;
																					}
																				}
																				v324 = v323;
																				v325 = and_r(v305, v324);
																				v326 = orr_r(v303, v325);
																				v327 = bic_r(v305, v326);
																				v328 = bic_r(v327, v185);
																				v329 = any(&v328);
																				if v329 {
																					v331 = fla((cx.fp as u64).wrapping_add(13824), 4);
																					v332 = icb69691d8f70bde7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v328, a0, a1, v293, v220, v331);
																					v334 = cne_r(v332, splat(0u32 as u32));
																					v335 = and_r(v328, v334);
																					v336 = bsl_r(v335, splat(if true { u32::MAX } else { 0 }), v277);
																					v314 = v336;
																					break 'b84;
																				} else {
																					v314 = v277;
																					break 'b84;
																				}
																			} else {
																				v314 = v277;
																				break 'b84;
																			}
																		}
																		v315 = bic_r(v284, v185);
																		v316 = any(&v315);
																		if v316 {
																			v340 = bsl_r(v315, add_r(v276, splat(1u32 as u32)), v276);
																			(v275, v276, v277) = (v315, v340, v314);
																			continue 'l58;
																		} else {
																			v280 = v314;
																			break 'b72;
																		}
																	} else {
																		v280 = v277;
																		break 'b72;
																	}
																} else {
																	v280 = v277;
																	break 'b72;
																}
															}
															if v210 {
																(v345, v346, v347, v348) = (v209, splat(0u32 as u32), v185, v186);
																'l85: loop {
																	v349 = any(&v345);
																	if v349 {
																		v352 = clt_r(v346, v41);
																		v353 = and_r(v345, v352);
																		v354 = any(&v353);
																		if v354 {
																			'b108: {
																				v361 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v346), R([vdupq_n_u32(0); 2]))), v353);
																				v362 = v361;
																				v365 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v346.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v366 = cat_w(v361, R([vdupq_n_u32(0); 2]));
																				v371 = orr_r(v365, ne64(and_r(shrv64(v220, and_r(lo::<2, 4>(v366), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v372 = and_r(v353, v371);
																				v373 = bic_r(v353, v372);
																				v374 = bic_r(v373, v347);
																				v375 = any(&v374);
																				if v375 {
																					'b111: {
																						v378 = v233;
																						v379 = and_r(v374, v378);
																						v380 = any(&v379);
																						if v380 {
																							v388 = i281b6e42bc39eff7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v379, a0, a1, v362, v220);
																							v390 = bsl_r(v379, ceq_r(v388, R([vdupq_n_u32(0); 2])), v233);
																							v393 = v390;
																							break 'b111;
																						} else {
																							v393 = v233;
																							break 'b111;
																						}
																					}
																					v394 = v393;
																					v395 = and_r(v374, v394);
																					v396 = orr_r(v372, v395);
																					v397 = bic_r(v374, v396);
																					v398 = bic_r(v397, v347);
																					v399 = any(&v398);
																					if v399 {
																						'b122: {
																							v401 = v280;
																							v402 = and_r(v398, v401);
																							v403 = any(&v402);
																							if v403 {
																								v406 = fla((cx.fp as u64).wrapping_add(13824), 4);
																								v407 = icb69691d8f70bde7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v402, a0, a1, v362, v220, v406);
																								v409 = bsl_r(v402, ceq_r(v407, splat(0u32 as u32)), v280);
																								v412 = v409;
																								break 'b122;
																							} else {
																								v412 = v280;
																								break 'b122;
																							}
																						}
																						v413 = v412;
																						v414 = and_r(v398, v413);
																						v415 = orr_r(v396, v414);
																						v416 = bic_r(v398, v415);
																						v417 = bic_r(v416, v347);
																						v418 = any(&v417);
																						if v418 {
																							'b127: {
																								v420 = fla((cx.fp as u64).wrapping_add(14080), 48);
																								v421 = fla((cx.fp as u64).wrapping_add(15616), 48);
																								v422 = (l64(a0)[first(&v417) & 7] as u64);
																								v424 = eq64(a0, splat64(v422 as u64));
																								v425 = bic_r(v417, v424);
																								v426 = (l64(a1)[first(&v417) & 7] as u64);
																								v428 = eq64(a1, splat64(v426 as u64));
																								v429 = bic_r(v417, v428);
																								v430 = orr_r(v425, v429);
																								v431 = any(&v430);
																								if v431 {
																									i7eb2837c83779046(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, a0, a1, v362, v220);
																									v435 = fla((cx.fp as u64).wrapping_add(33280), 48);
																									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(33280), &v417, 48);
																									break 'b127;
																								} else {
																									i57219f37406a56c2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v422, v426, v362, v220);
																									v439 = fla((cx.fp as u64).wrapping_add(33280), 48);
																									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(33280), &v417, 48);
																									break 'b127;
																								}
																							}
																							cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(15616), &v417, 48);
																							v443 = fla((cx.fp as u64).wrapping_add(14124), 48);
																							v444 = ld_u32(((cx.fp as u64).wrapping_add(14124)) as *const u8, iota(0), 48);
																							v446 = ceq_r(v444, splat(0u32 as u32));
																							v447 = and_r(v417, v446);
																							v448 = bsl_r(v447, splat(if false { u32::MAX } else { 0 }), v348);
																							v449 = orr_r(v347, v447);
																							v450 = bic_r(v417, v415);
																							v451 = bic_r(v450, v449);
																							v452 = any(&v451);
																							if v452 {
																								'b132: {
																									v454 = fla((cx.fp as u64).wrapping_add(17152), 8);
																									v455 = i6b8bee3882f7dff8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v451, v420, v204, v216);
																									{ let i = words2(iota(0)); stj_u64(v451, v455, |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v457 = fla((cx.fp as u64).wrapping_add(17408), 8);
																									v458 = fla((cx.fp as u64).wrapping_add(14088), 48);
																									v459 = ld_u64(((cx.fp as u64).wrapping_add(14088)) as *const u8, iota(0), 48);
																									v460 = ge64(splat64(4294967295u64 as u64), v216);
																									v463 = and_r(v460, ge64(splat64(4294967295u64 as u64), v459));
																									v464 = and_r(v451, v463);
																									v466 = shr64(mul64(v216, v459), (16u64 as u32) % 64);
																									v467 = bic_r(v451, v415);
																									v468 = bic_r(v467, v464);
																									v469 = any(&v468);
																									if v469 {
																										v473 = ge64(v216, v459);
																										v474 = bic_r(v468, v473);
																										v475 = bsl_w(v474, v459, v216);
																										v476 = bsl_w(v474, v216, v459);
																										v478 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v468, shr64(v475, (16u64 as u32) % 64), v476);
																										v479 = bsl_w(v468, v478, v466);
																										v482 = v479;
																										break 'b132;
																									} else {
																										v482 = v466;
																										break 'b132;
																									}
																								}
																								{ let i = words2(iota(0)); stj_u64(v451, v482, |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v484 = fla((cx.fp as u64).wrapping_add(17664), 8);
																								{ let i = words2(iota(0)); stj_u64(v451, orr_r(v220, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v366), splat(63)))), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v488 = i5153b008fb001271(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v451, a0, a1, v484, v454, v457);
																								v490 = ceq_r(v488, R([vdupq_n_u32(0); 2]));
																								v491 = and_r(v451, v490);
																								v492 = bsl_r(v491, splat(if false { u32::MAX } else { 0 }), v448);
																								v493 = orr_r(v449, v491);
																								v494 = bic_r(v467, v493);
																								v495 = any(&v494);
																								if v495 {
																									v497 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																									v498 = i0df300af06ea92b1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v494, a3, a4, v41, v497);
																									v500 = add_r(a4, mul_r(splat(24u32 as u32), v498));
																									v501 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																									v503 = add64(a3, cat_w(v500, R([vdupq_n_u32(0); 2])));
																									v504 = lda_u64(v503, v494);
																									v506 = lt64(v501, v504);
																									v507 = and_r(v494, v506);
																									v508 = any(&v507);
																									if v508 {
																										v511 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																										sta_u64(v503, v507, v511);
																										v515 = add64(a3, cat_w(add_r(v500, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v516 = ld64n((cx.fp as u64).wrapping_add(17408) as u64);
																										sta_u64(v515, v507, v516);
																										v520 = add64(a3, cat_w(add_r(v500, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v521 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																										sta_u64(v520, v507, v521);
																										v526 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v498)), R([vdupq_n_u32(0); 2])));
																										sta_u32(v526, v507, orr_r(v184, R(core::array::from_fn(|r| vshlq_u32(v346.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																										(v383, v384) = (v493, v492);
																										break 'b108;
																									} else {
																										(v383, v384) = (v493, v492);
																										break 'b108;
																									}
																								} else {
																									(v383, v384) = (v493, v492);
																									break 'b108;
																								}
																							} else {
																								(v383, v384) = (v449, v448);
																								break 'b108;
																							}
																						} else {
																							(v383, v384) = (v347, v348);
																							break 'b108;
																						}
																					} else {
																						(v383, v384) = (v347, v348);
																						break 'b108;
																					}
																				} else {
																					(v383, v384) = (v347, v348);
																					break 'b108;
																				}
																			}
																			v385 = bic_r(v353, v383);
																			v386 = any(&v385);
																			if v386 {
																				v533 = bsl_r(v385, add_r(v346, splat(1u32 as u32)), v346);
																				(v345, v346, v347, v348) = (v385, v533, v383, v384);
																				continue 'l85;
																			} else {
																				(v223, v224) = (v383, v384);
																				break 'b43;
																			}
																		} else {
																			(v223, v224) = (v347, v348);
																			break 'b43;
																		}
																	} else {
																		(v223, v224) = (v347, v348);
																		break 'b43;
																	}
																}
															} else {
																(v223, v224) = (v185, v186);
																break 'b43;
															}
														}
													}
												} else {
													(v223, v224) = (v185, v186);
													break 'b43;
												}
											}
											v225 = bic_r(v196, v223);
											v226 = any(&v225);
											if v226 {
												v537 = bsl_r(v225, add_r(v184, splat(1u32 as u32)), v184);
												(v183, v184, v185, v186) = (v225, v537, v223, v224);
												continue 'l32;
											} else {
												(v189, v190) = (v223, v224);
												break 'b37;
											}
										} else {
											(v189, v190) = (v185, v186);
											break 'b37;
										}
									} else {
										(v189, v190) = (v185, v186);
										break 'b37;
									}
								}
								v191 = bic_r(v135, v189);
								v192 = any(&v191);
								if v192 {
									v540 = sub_r(v116, splat(1u32 as u32));
									v545 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v540)), R([vdupq_n_u32(0); 2]))), v191);
									v547 = eq64(v545, splat64(18446744073709551615u64 as u64));
									v548 = and_r(v191, v547);
									v549 = bsl_r(v548, splat(if false { u32::MAX } else { 0 }), v190);
									v550 = orr_r(v189, v548);
									v551 = bic_r(v191, v550);
									v552 = any(&v551);
									if v552 {
										(v557, v558, v559) = (v551, v540, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v560 = any(&v557);
												if v560 {
													v567 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v558)), R([vdupq_n_u32(0); 2])));
													v568 = lda_u32(v567, v557);
													v570 = cne_r(v568, splat(4294967295u32 as u32));
													v571 = and_r(v557, v570);
													v572 = any(&v571);
													if v572 {
														v576 = bsl_r(v571, add_r(v559, splat(1u32 as u32)), v559);
														v577 = bic_r(v571, v550);
														v578 = any(&v577);
														if v578 {
															v581 = lda_u32(v567, v577);
															v583 = bsl_r(v577, and_r(v581, splat(65535u32 as u32)), v558);
															(v557, v558, v559) = (v577, v583, v576);
															continue 'l50;
														} else {
															v562 = v576;
															break 'b61;
														}
													} else {
														v562 = v559;
														break 'b61;
													}
												} else {
													v562 = v559;
													break 'b61;
												}
											}
											(v586, v587, v588, v589) = (v551, v540, v562, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v590 = any(&v586);
													if v590 {
														v597 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v587)), R([vdupq_n_u32(0); 2])));
														v598 = lda_u32(v597, v586);
														v600 = cne_r(v598, splat(4294967295u32 as u32));
														v601 = and_r(v586, v600);
														v602 = any(&v601);
														if v602 {
															v605 = add_r(a4, splat(114688u32 as u32));
															v606 = lda_u32(v597, v601);
															v611 = lda_u8(add64(a3, cat_w(add_r(v605, R(core::array::from_fn(|r| vshlq_u32(v606.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v601);
															v613 = bsl_r(v601, sub_r(v588, splat(1u32 as u32)), v588);
															v615 = lda_u32(add64(a1, splat64(56u64 as u64)), v601);
															sta_u8(add64(a5, cat_w(add_r(add_r(v615, splat(24u32 as u32)), v613), R([vdupq_n_u32(0); 2]))), v601, v611);
															v624 = bsl_w(v601, orr_r(v589, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v611, R([vdupq_n_u32(0); 2]))), splat(63)))), v589);
															v625 = bic_r(v601, v550);
															v626 = any(&v625);
															if v626 {
																v629 = lda_u32(v597, v625);
																v631 = bsl_r(v625, and_r(v629, splat(65535u32 as u32)), v587);
																(v586, v587, v588, v589) = (v625, v631, v613, v624);
																continue 'l67;
															} else {
																v592 = v624;
																break 'b81;
															}
														} else {
															v592 = v589;
															break 'b81;
														}
													} else {
														v592 = v589;
														break 'b81;
													}
												}
												'b96: {
													if v552 {
														(v634, v635) = (0u32, v562);
														'l95: loop {
															'b105: {
																v636 = (v634 as u64);
																v640 = eq64(and_r(shr64(v592, (v636 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v641 = and_r(v551, v640);
																v642 = any(&v641);
																if v642 {
																	v649 = lda_u32(add64(a1, splat64(56u64 as u64)), v641);
																	v653 = add64(a5, cat_w(add_r(add_r(v649, splat(24u32 as u32)), v635), R([vdupq_n_u32(0); 2])));
																	sta_u8(v653, v641, splat(((v634 as u8)) as u32));
																	v657 = bsl_r(v641, add_r(v635, splat(1u32 as u32)), v635);
																	v660 = v657;
																	break 'b105;
																} else {
																	v660 = v635;
																	break 'b105;
																}
															}
															if v552 {
																v662 = v634.wrapping_add(1u32);
																if v552 {
																	if ((v662 < 64u32)) {
																		(v634, v635) = (v662, v660);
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
												v644 = bsl_r(v551, splat(if true { u32::MAX } else { 0 }), v549);
												v114 = v644;
												break 'b14;
											}
										}
									} else {
										v114 = v549;
										break 'b14;
									}
								} else {
									v114 = v190;
									break 'b14;
								}
							}
						} else {
							v114 = v133;
							break 'b14;
						}
					}
				} else {
					v114 = v108;
					break 'b14;
				}
			} else {
				v114 = v42;
				break 'b14;
			}
		}
		return v114;
	}
}

/// `phase_ranges`, called.
pub(super) unsafe fn i4d0b4ccfb038d471(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: i64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v129: R<2>;
	v3 = k;
	v19 = fla((cx.fp as u64).wrapping_add(3584), 288);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v3, 288);
	(v22, v23, v24, v25) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v37 = add64(v19, splat64(12u64 as u64));
				v39 = mul64(cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v40 = add64(v37, v39);
				v41 = lda_u32(v40, v22);
				v43 = cge_r(v23, v41);
				v44 = and_r(v22, v43);
				v45 = any(&v44);
				if v45 {
					v48 = lda_u32(v40, v44);
					v51 = lda_u32(add64(add64(v19, splat64(24u64 as u64)), v39), v44);
					v54 = bsl_r(v44, add_r(v25, mul_r(v48, v51)), v25);
					v55 = lda_u32(v40, v44);
					v57 = bsl_r(v44, sub_r(v23, v55), v23);
					v59 = bsl_r(v44, add_r(v24, splat(1u32 as u32)), v24);
					(v22, v23, v24, v25) = (v44, v57, v59, v54);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = add64(v19, splat64(24u64 as u64));
		v30 = mul64(cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v31 = add64(v28, v30);
		v32 = lda_u32(v31, v3);
		v34 = add_r(v25, mul_r(v23, v32));
		v35 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v62, v63, v64, v65) = (v3, splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v35 as u64));
		'l7: loop {
			'b12: {
				v66 = any(&v62);
				if v66 {
					v93 = lda_u32(v31, v62);
					v95 = clt_r(v63, v93);
					v96 = and_r(v62, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(a1, v96);
						v101 = add64(a1, splat64(16u64 as u64));
						v102 = lda_u32(v101, v96);
						v104 = mul_r(splat(16u32 as u32), add_r(v34, v63));
						v108 = lda_u64(add64(v100, cat_w(add_r(v102, v104), R([vdupq_n_u32(0); 2]))), v96);
						v109 = lda_u64(a1, v96);
						v110 = lda_u32(v101, v96);
						v115 = lda_u64(add64(v109, cat_w(add_r(add_r(v110, v104), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
						v117 = lt64s(v108, v64);
						v118 = bic_r(v96, v117);
						v120 = bsl_w(v96, bsl_w(v118, v64, v108), v64);
						v122 = lt64s(v65, v115);
						v123 = bic_r(v96, v122);
						v125 = bsl_w(v96, bsl_w(v123, v65, v115), v65);
						if v97 {
							v129 = bsl_r(v96, add_r(v63, splat(1u32 as u32)), v63);
							(v62, v63, v64, v65) = (v96, v129, v120, v125);
							continue 'l7;
						} else {
							(v68, v69) = (v120, v125);
							break 'b12;
						}
					} else {
						(v68, v69) = (v64, v65);
						break 'b12;
					}
				} else {
					(v68, v69) = (v64, v65);
					break 'b12;
				}
			}
			v71 = lda_u32(add64(v19, v30), v3);
			v72 = add_r(v71, splat(120u32 as u32));
			v75 = cat_w(and_r(v72, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v78 = lda_u32(add64(a0, cat_w(v72, R([vdupq_n_u32(0); 2]))), v3);
			v82 = lo::<2, 4>(add64(v75, mul64(sx64(v78), splat64((8i64 as i64) as u64))));
			v84 = add_r(v82, mul_r(splat(16u32 as u32), v23));
			sta_u64(add64(a0, cat_w(v84, R([vdupq_n_u32(0); 2]))), v3, v68);
			sta_u64(add64(a0, cat_w(add_r(v84, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3, v69);
			return ;
		}
	}
}

/// `runs_net`, called.
#[inline]
pub(super) unsafe fn i4d0db7dbc4f37233(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i608a6bcb7616946d(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, splat(v12 as u32));
	return v13;
}

/// `ch_mark_groups`, called.
pub(super) unsafe fn i4d39d44a69557000(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v70: u32;
	let mut v71: u32;
	let mut v56: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v209: u32;
	let mut v67: u32;
	let mut v113: u32;
	let mut v82: u32;
	let mut v203: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v109: u32;
	let mut v117: u32;
	let mut v91: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v128: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v167: bool;
	let mut v174: u32;
	let mut v181: u32;
	v1 = k;
	v23 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v24 = a1.wrapping_add(48u32);
	if ((0u32 < v23)) {
		(v27, v28) = (v24, 0u32);
		'l3: loop {
			'b8: {
				v31 = a0.wrapping_add(((v27.wrapping_add(8u32) as u64)));
				v32 = (((v31 as u64)) as *const u32).read_unaligned();
				v36 = v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))));
				v39 = (((a0.wrapping_add(((v27 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 == 2u32)) {
					'b11: {
						v44 = (((v31 as u64)) as *const u32).read_unaligned();
						v47 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
						v48 = (((v47 as u64)) as *const u32).read_unaligned();
						v52 = (((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v53 = any(&v1);
						if v53 {
							if ((0u32 < v44)) {
								(v58, v59, v60) = (0u32, 0u32, 0u32);
								'l14: loop {
									'b26: {
										v67 = (((a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v67 == 6u32)) {
											v82 = 1u32;
											break 'b26;
										} else {
											v82 = v59;
											break 'b26;
										}
									}
									'b35: {
										if ((v67 == 1u32)) {
											v86 = (v60 | 1u32.wrapping_shl(v58 as u32));
											v89 = v86;
											break 'b35;
										} else {
											v89 = v60;
											break 'b35;
										}
									}
									if v53 {
										v91 = v58.wrapping_add(1u32);
										if v53 {
											if ((v91 < v44)) {
												(v58, v59, v60) = (v91, v82, v89);
												continue 'l14;
											} else {
												(v70, v71) = (v82, v89);
												break 'b11;
											}
										} else {
											(v70, v71) = (v82, v89);
											break 'b11;
										}
									} else {
										(v70, v71) = (v82, v89);
										break 'b11;
									}
								}
							} else {
								(v70, v71) = (0u32, 0u32);
								break 'b11;
							}
						} else {
							(v70, v71) = (0u32, 0u32);
							break 'b11;
						}
					}
					'b23: {
						if ((((v48 & 255u32)) == 255u32)) {
							if ((v70 == 0u32)) {
								if ((v71 != 0u32)) {
									if ((v52 != 4294967295u32)) {
										'b40: {
											v109 = v23.wrapping_sub(1u32).wrapping_sub(v28);
											if ((v109 < 8u32)) {
												v117 = v109;
												break 'b40;
											} else {
												v117 = 8u32;
												break 'b40;
											}
										}
										if v53 {
											if ((1u32 <= v117)) {
												(v119, v120, v121) = (v36, 1u32, 0u32);
												'l49: loop {
													'b54: {
														v124 = (((a0.wrapping_add(((v119 as u64))) as u64)) as *const u32).read_unaligned();
														v128 = (((a0.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v124 != 3u32)) {
															if ((v124 != 4u32)) {
																if ((v124 != 5u32)) {
																	v113 = v121;
																	break 'b23;
																} else {
																	break 'b54;
																}
															} else {
																break 'b54;
															}
														} else {
															break 'b54;
														}
													}
													'b61: {
														if v53 {
															'b64: {
																v148 = (((a0.wrapping_add(((v119.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v149 = i4809e0cb19bd3ce1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i9ba070ce1cd0be18(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i4809e0cb19bd3ce1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 0u32);
																					if ((((v174 & v71)) == v71)) {
																						v181 = (v121 | 1u32.wrapping_shl(v120.wrapping_sub(1u32) as u32));
																						v184 = v181;
																						break 'b64;
																					} else {
																						v184 = v121;
																						break 'b64;
																					}
																				} else {
																					v184 = v121;
																					break 'b64;
																				}
																			} else {
																				v184 = v121;
																				break 'b64;
																			}
																		} else {
																			v184 = v121;
																			break 'b64;
																		}
																	} else {
																		v184 = v121;
																		break 'b64;
																	}
																} else {
																	v184 = v121;
																	break 'b64;
																}
															}
															v188 = (((a0.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v192 = v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v188))));
															(v155, v156) = (v192, v184);
															break 'b61;
														} else {
															(v155, v156) = (v119, v121);
															break 'b61;
														}
													}
													if v53 {
														v194 = v120.wrapping_add(1u32);
														if v53 {
															if ((v194 <= v117)) {
																(v119, v120, v121) = (v155, v194, v156);
																continue 'l49;
															} else {
																v113 = v156;
																break 'b23;
															}
														} else {
															v113 = v156;
															break 'b23;
														}
													} else {
														v113 = v156;
														break 'b23;
													}
												}
											} else {
												v113 = 0u32;
												break 'b23;
											}
										} else {
											v113 = 0u32;
											break 'b23;
										}
									} else {
										v113 = 0u32;
										break 'b23;
									}
								} else {
									v113 = 0u32;
									break 'b23;
								}
							} else {
								v113 = 0u32;
								break 'b23;
							}
						} else {
							v113 = 0u32;
							break 'b23;
						}
					}
					if v53 {
						v203 = (v48 & ((!33423360u32)));
						(((v47 as u64)) as *mut u32).write_unaligned(((v203 | v113.wrapping_shl(17u32 as u32))));
						break 'b8;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v56 = any(&v1);
			if v56 {
				v209 = v28.wrapping_add(1u32);
				if v56 {
					if ((v209 < v23)) {
						(v27, v28) = (v36, v209);
						continue 'l3;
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

/// `wv_find`, called.
pub(super) unsafe fn i4d55179a82ddc6ec(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v37: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	v1 = k;
	v17 = R([vdupq_n_u32(0); 2]);
	v21 = 0u32;
	v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v24 = v23.wrapping_sub(1u32);
	v25 = i5ff1ca25aee303ce(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, splat(v24 as u32));
	(v28, v29, v30, v31, v32) = (v1, splat(0u32 as u32), v26, splat(v21 as u32), v17);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(v29, splat(v24 as u32));
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
						v52 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = i76f37b75eea44e09(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v58, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v81 = bsl_r(v77, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31, v32) = (v77, v81, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `probe_may`, called.
pub(super) unsafe fn i4d9264c090b24b57(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v112: R<2>;
	let mut v115: i64;
	let mut v116: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v127: R<4>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v148: u32;
	let mut v144: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v164: R<2>;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v154: u32;
	let mut v157: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = v23.wrapping_add(432u64);
	v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v8, splat(0u32 as u32), v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = add_r(splat(64u32 as u32), mul_r(v29, splat(16u32 as u32)));
					v47 = add_r(v46, splat(4u32 as u32));
					v50 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v41, v47), 1);
					v52 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v29));
					v55 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v41, v52), 1);
					v58 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v41, v46), 1);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = a0.wrapping_add(304u64);
					v64 = (((base_on(&v62, (v63 as u64)) as u64)) as *const u32).read_unaligned();
					v66 = and_r(v60, ceq_r(v50, splat(v64 as u32)));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, splat(0u32 as u32), v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(v72, v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v93 = add_r(add_r(v46, splat(8u32 as u32)), v72);
									v96 = ld_u8((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v88, v93), 1);
									v97 = v96;
									v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = bsl_r(v88, ceq_r(v97, and_r((lo::<2, 4>(shrv64(splat64(v99 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v72), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v112 = bsl_r(v107, add_r(v72, splat(1u32 as u32)), v72);
										(v71, v72, v73) = (v107, v112, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b22: {
									v115 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v116 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v116 > 1u32)) {
										'b27: {
											if v83 {
												v148 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v148)) {
													(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v140 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, v139);
														v142 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v138, ((v140 as u64)));
														if v83 {
															v154 = v139.wrapping_add(1u32);
															if v83 {
																v157 = (((v63 as u64)) as *const u32).read_unaligned();
																if ((v154 < v157)) {
																	(v138, v139) = (v142, v154);
																	continue 'l28;
																} else {
																	v144 = v142;
																	break 'b27;
																}
															} else {
																v144 = v142;
																break 'b27;
															}
														} else {
															v144 = v142;
															break 'b27;
														}
													}
												} else {
													v144 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v145 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v144, 24301u64);
										v146 = v145;
										v127 = v146;
										break 'b22;
									} else {
										v127 = splat64(v115 as u64);
										break 'b22;
									}
								}
								v128 = lo::<2, 4>(v55);
								v130 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v127);
								v131 = i3d8917cfaee6224f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v128, v130);
								v133 = ceq_r(v131, splat(0u32 as u32));
								v134 = and_r(v82, v133);
								v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v31);
								v136 = orr_r(v30, v134);
								(v120, v121) = (v136, v135);
								break 'b19;
							} else {
								(v120, v121) = (v30, v31);
								break 'b19;
							}
						}
						v122 = bic_r(v41, v120);
						v123 = any(&v122);
						if v123 {
							v164 = bsl_r(v122, add_r(v29, splat(1u32 as u32)), v29);
							(v28, v29, v30, v31) = (v122, v164, v120, v121);
							continue 'l1;
						} else {
							(v34, v35) = (v120, v121);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `ranged_get`, called.
pub(super) unsafe fn i4deaafff6fa74b1a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v74: R<4>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v72: R<4>;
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
			v53 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v64 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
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

/// `cache_index_one`, called.
pub(super) unsafe fn i4e71891ebb460fff(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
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
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i7c7fe6ff472504e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `enc_forms`, called.
pub(super) unsafe fn i4e7329df8b97e8e7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v15 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v23 = clt_r(a2, splat(v15 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			if ((v17 != 1u32)) {
				(v30, v31) = (v24, splat(1u32 as u32));
				break 'b5;
			} else {
				v36 = i82514647f182f191(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v24, a1, v15, a2);
				v38 = cne_r(v36, splat(0u32 as u32));
				v39 = bic_r(v24, v38);
				v40 = bsl_r(v39, splat(3u32 as u32), splat(6u32 as u32));
				(v30, v31) = (v24, v40);
				break 'b5;
			}
		} else {
			(v30, v31) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v32 = bic_r(v0, v30);
		v33 = any(&v32);
		if v33 {
			v43 = cge_r(a2, splat(v15.wrapping_add(v19) as u32));
			v48 = and_r(v43, cge_r(sub_r(sub_r(a2, splat(v15 as u32)), splat(v19 as u32)), splat(v21 as u32)));
			v49 = and_r(v32, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v31);
			v51 = orr_r(v30, v49);
			v52 = bic_r(v32, v51);
			v53 = bsl_r(v52, splat(1u32 as u32), v50);
			v56 = v53;
			break 'b8;
		} else {
			v56 = v31;
			break 'b8;
		}
	}
	return v56;
}

/// `wv_rhead`, called.
pub(super) unsafe fn i4ed0be24650fb05a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10240);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (cx.fp as u64).wrapping_add(10272);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10276);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			'b12: {
				v60 = splat(if ((!v58)) { u32::MAX } else { 0 });
				v61 = and_r(v40, v60);
				v62 = any(&v61);
				if v62 {
					v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v69 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v61, v66), 1);
					v70 = bsl_r(v61, v69, v39);
					v71 = orr_r(v38, v61);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v38, v39);
					break 'b12;
				}
			}
			v76 = bic_r(v40, v74);
			v77 = any(&v76);
			if v77 {
				v79 = i3808afbac743e7f1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v76, v17, a1, a2, a3);
				v80 = bsl_r(v76, v79, v75);
				v51 = v80;
				break 'b8;
			} else {
				v51 = v75;
				break 'b8;
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `wv_hole`, called.
pub(super) unsafe fn i4ed3cb8df0583ca6(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v29: u32;
	let mut v31: bool;
	let mut v33: u32;
	v1 = k;
	v9 = a0.wrapping_add(324u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v11 as u32), a1), splat(0u32 as u32))));
	if ((0u32 < v10)) {
		v18 = 0u32;
		'l3: loop {
			'b6: {
				v19 = 4u32.wrapping_mul(v18);
				v20 = add_r(v15, splat(v19 as u32));
				v22 = add64(splat64(a0 as u64), cat_w(v20, R([vdupq_n_u32(0); 2])));
				if ((v18 == 0u32)) {
					v29 = 4294967295u32;
					break 'b6;
				} else {
					v29 = 0u32;
					break 'b6;
				}
			}
			{ let i = words2(v20); stj_u32(v1, splat(v29 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v31 = any(&v1);
			if v31 {
				v33 = v18.wrapping_add(1u32);
				if v31 {
					if ((v33 < v10)) {
						v18 = v33;
						continue 'l3;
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

/// `clif_tape_end`, called.
pub(super) unsafe fn i4eff69dfb017dc8b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i491566270c922271(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ib182d8b15868d919(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `k0_pass_docs`'s chunk of every lane.
pub(super) unsafe fn i4f36a11bc4e305e0(cx: Cx) {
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
	i056f982424da0e83(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_col_at`, called.
pub(super) unsafe fn i4f36fb543f578f54(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: u64;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(splat(a1 as u32), v57);
	return add_r(v58, mul_r(v51, splat(v18 as u32)));
}

/// `clif_f16_end_stated`, called.
pub(super) unsafe fn i4f901ae65d1d4bd7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i2dd9bbd4aedee6c6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = ide4dee068a7172dd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<2, 4>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = i22dfbd55f34746f5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `plan_lines_fold_inner`, called.
pub(super) unsafe fn i4fa89531efa9716a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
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
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			if ((v113 != 0u64)) {
				v118 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v118);
				ifba4bf7b49acecd5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v119, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v81)));
				return ;
			} else {
				if v101 {
					v125 = (cx.fp as u64).wrapping_add(19968);
					i31b7000185c274f1(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v70);
					v127 = (cx.fp as u64).wrapping_add(43008);
					core::ptr::copy((v127 as u64) as *const u8, (v125 as u64) as *mut u8, 216);
					v130 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v130);
					v133 = (((v67.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v133);
					v136 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v136);
					i3129c915a11b0485(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v125, v131, v134, v137, v81);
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

/// `merge_segments_items_inner`, called.
pub(super) unsafe fn i4fac560c408a5b87(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
									ibc15ec4b71778b36(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, false);
									v151 = fla((cx.fp as u64).wrapping_add(66560), 216);
									cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(66560), &v115, 216);
									cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(34816), &v115, 216);
									v154 = fla((cx.fp as u64).wrapping_add(41728), 64);
									v155 = v142.wrapping_add(4u64);
									v156 = (((v155 as u64)) as *const u32).read_unaligned();
									v157 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v156 as u32));
									v158 = fla((cx.fp as u64).wrapping_add(28116), 216);
									v159 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
									v160 = fla((cx.fp as u64).wrapping_add(43776), 64);
									v161 = (l64(v157)[first(&v115) & 7] as u64);
									v163 = eq64(v157, splat64(v161 as u64));
									v164 = bic_r(v115, v163);
									v165 = any(&v164);
									if v165 {
										i3891942290728e77(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v157, v159);
										v174 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									} else {
										if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v161, v159);
										v178 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v182 = (((v155 as u64)) as *const u32).read_unaligned();
								v183 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v182 as u32));
								v184 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
								v168 = v184;
								break 'b27;
							} else {
								v168 = splat(v44 as u32);
								break 'b27;
							}
						}
						v170 = (words2(bsl_r(v137, splat(0u32 as u32), v168))[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v170);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_first`, called.
pub(super) unsafe fn i4fcd2a7fdb73b3b8(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `ch_is_test`, called.
pub(super) unsafe fn i500932c564a75a83(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v126: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v112: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v157: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v166: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v175: R<2>;
	let mut v182: R<2>;
	v4 = k;
	v17 = R([vdupq_n_u32(0); 2]);
	v23 = false;
	v25 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v26 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a6);
	v27 = i1cf0ff684439e4b4(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a6);
	v28 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, v25, a6);
	v29 = fla((cx.fp as u64).wrapping_add(19200), 80);
	ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, v28);
	v31 = fla((cx.fp as u64).wrapping_add(31232), 80);
	cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v4, 80);
	v33 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v29, a6, splat(4u32 as u32));
	v34 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, v25, a6);
	ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, v34);
	cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v4, 80);
	v37 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v29, a6, splat(5u32 as u32));
	v38 = i8a466901cc97258a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a4, a5, v26, v27);
	(v40, v41, v42, v43, v44, v45) = (v4, splat(0u32 as u32), splat(if v23 { u32::MAX } else { 0 }), v17, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v46 = any(&v40);
			if v46 {
				v56 = clt_r(v41, v38);
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					'b13: {
						v61 = i23a5d9a260da3e27(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v57, a0, a4, a5, v26, v27, v41);
						v63 = ceq_r(v61, splat(4294967295u32 as u32));
						v64 = and_r(v57, v63);
						v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v42);
						v66 = orr_r(v43, v64);
						v67 = bic_r(v57, v66);
						v68 = any(&v67);
						if v68 {
							v71 = cat_w(v61, R([vdupq_n_u32(0); 2]));
							v72 = fla((cx.fp as u64).wrapping_add(11520), 8);
							v73 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v67, splat64(a0 as u64), a4, v71, v72);
							v75 = ceq_r(v73, splat(0u32 as u32));
							v76 = and_r(v67, v75);
							v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v65);
							v78 = orr_r(v66, v76);
							v79 = bic_r(v67, v78);
							v80 = any(&v79);
							if v80 {
								'b23: {
									v90 = ceq_r(v73, splat(1u32 as u32));
									v91 = v90;
									v92 = and_r(v79, v91);
									v93 = any(&v92);
									if v93 {
										v96 = ld64n((cx.fp as u64).wrapping_add(11520) as u64);
										v97 = i4176083a9ee8ee7f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v92, a1, a2, a3, v96);
										v99 = bsl_r(v92, ceq_r(v97, splat(4294967295u32 as u32)), v90);
										v102 = v99;
										break 'b23;
									} else {
										v102 = v90;
										break 'b23;
									}
								}
								v103 = v102;
								v104 = and_r(v79, v103);
								v105 = bsl_r(v104, splat(if true { u32::MAX } else { 0 }), v44);
								v107 = ceq_r(v73, splat(6u32 as u32));
								v108 = and_r(v79, v107);
								v109 = bsl_r(v108, splat(if true { u32::MAX } else { 0 }), v45);
								(v83, v84, v85, v86) = (v78, v77, v105, v109);
								break 'b13;
							} else {
								(v83, v84, v85, v86) = (v78, v77, v44, v45);
								break 'b13;
							}
						} else {
							(v83, v84, v85, v86) = (v66, v65, v44, v45);
							break 'b13;
						}
					}
					v87 = bic_r(v57, v83);
					v88 = any(&v87);
					if v88 {
						v112 = bsl_r(v87, add_r(v41, splat(1u32 as u32)), v41);
						(v40, v41, v42, v43, v44, v45) = (v87, v112, v84, v83, v85, v86);
						continue 'l1;
					} else {
						(v48, v49, v50, v51) = (v83, v85, v84, v86);
						break 'b6;
					}
				} else {
					(v48, v49, v50, v51) = (v43, v44, v42, v45);
					break 'b6;
				}
			} else {
				(v48, v49, v50, v51) = (v43, v44, v42, v45);
				break 'b6;
			}
		}
		'b16: {
			v52 = bic_r(v4, v48);
			v53 = any(&v52);
			if v53 {
				v115 = v49;
				v116 = and_r(v52, v115);
				v117 = bsl_r(v116, splat(if false { u32::MAX } else { 0 }), v50);
				v118 = orr_r(v48, v116);
				v119 = bic_r(v52, v118);
				v120 = any(&v119);
				if v120 {
					v126 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
					v129 = eq64(v33, splat64(((v126 as i64)) as u64));
					v130 = and_r(v119, v129);
					v132 = bsl_r(v130, ceq_r(v51, R([vdupq_n_u32(0); 2])), v117);
					v133 = orr_r(v118, v130);
					v134 = bic_r(v119, v133);
					v135 = any(&v134);
					if v135 {
						'b28: {
							v139 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
							v141 = eq64(v33, splat64(((v139 as i64)) as u64));
							v142 = v141;
							v143 = bic_r(v134, v142);
							v144 = any(&v143);
							if v144 {
								'b31: {
									v147 = ceq_r(a7, R([vdupq_n_u32(0); 2]));
									v148 = and_r(v51, v147);
									v150 = and_r(v148, ceq_r(a8, R([vdupq_n_u32(0); 2])));
									v151 = v150;
									v152 = bic_r(v143, v151);
									v153 = any(&v152);
									if v153 {
										'b34: {
											v159 = v147;
											v160 = and_r(v152, v159);
											v161 = any(&v160);
											if v161 {
												'b35: {
													v168 = eq64(v37, a9);
													v169 = v168;
													v170 = bic_r(v160, v169);
													v171 = any(&v170);
													if v171 {
														v177 = idd41a813116cf83a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v170, a0, v37);
														v178 = bsl_r(v170, v177, v168);
														v181 = v178;
														break 'b35;
													} else {
														v181 = v168;
														break 'b35;
													}
												}
												v182 = bsl_r(v160, v181, v147);
												v174 = v182;
												break 'b34;
											} else {
												v174 = v147;
												break 'b34;
											}
										}
										v175 = bsl_r(v152, v174, v150);
										v164 = v175;
										break 'b31;
									} else {
										v164 = v150;
										break 'b31;
									}
								}
								v166 = bsl_r(v143, ceq_r(v164, R([vdupq_n_u32(0); 2])), v141);
								v156 = v166;
								break 'b28;
							} else {
								v156 = v141;
								break 'b28;
							}
						}
						v157 = bsl_r(v134, v156, v132);
						v123 = v157;
						break 'b16;
					} else {
						v123 = v132;
						break 'b16;
					}
				} else {
					v123 = v117;
					break 'b16;
				}
			} else {
				v123 = v50;
				break 'b16;
			}
		}
		return v123;
	}
}

/// `phase_segments`, called.
pub(super) unsafe fn i501e80ddab708f55(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v137: R<2>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v29);
			v45 = ic0cf6cca5b0e6f4e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(212u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v94);
									v115 = ic0cf6cca5b0e6f4e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v100);
						v129 = ie4fc27a780038368(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v137 = bsl_r(v132, add_r(v72, splat(1u32 as u32)), v72);
							(v71, v72, v73) = (v132, v137, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v140 = lda_u64(a1, v81);
					{ let a = l64(add64(v140, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v145 = lda_u64(a1, v66);
			v147 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v151 = add64(v145, cat_w(add_r(v147, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2])));
			v152 = v77;
			v153 = bic_r(v66, v152);
			v154 = v78;
			v155 = bic_r(v153, v154);
			sta_u32(v151, v66, bsl_r(v153, bsl_r(v155, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i50267f9a89df11ee(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v46: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<2, 4>(v17);
			v20 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
			v21 = R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v23 = orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v24 = R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v26 = orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
			v36 = eor_r(v32, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
			v38 = eor_r(v34, R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v40 = eor_r(v36, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 2]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i50b6a7ce65031cda(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<4>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i33cc1f44aec6c19e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(splat(v22 as u32), mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `consolidate_digests_items_inner`, called.
pub(super) unsafe fn i50eac912ac2ca913(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i323b7c5e7f0f10f1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

