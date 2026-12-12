//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `blk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a9b9e697edaab4d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v98: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v111: R<2>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<2>;
	let mut v135: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v148: R<2>;
	let mut v160: bool;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v172: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v185: R<2>;
	let mut v197: bool;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<2>;
	let mut v209: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v222: R<2>;
	let mut v234: bool;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v246: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v259: R<2>;
	let mut v271: bool;
	let mut v273: R<2>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v283: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v296: R<2>;
	let mut v308: bool;
	let mut v310: R<2>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v320: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v333: R<2>;
	let mut v345: bool;
	let mut v347: R<2>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<2>;
	let mut v357: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: R<1>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v370: R<2>;
	let mut v382: bool;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v394: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v407: R<2>;
	let mut v419: bool;
	let mut v421: R<2>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v443: R<2>;
	let mut v431: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v444: R<2>;
	let mut v456: bool;
	let mut v458: R<2>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v480: R<2>;
	let mut v468: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v487: R<1>;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v481: R<2>;
	let mut v493: bool;
	let mut v495: R<2>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v505: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v524: R<1>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v518: R<2>;
	let mut v530: bool;
	let mut v532: R<2>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v554: R<2>;
	let mut v542: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<1>;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v555: R<2>;
	let mut v567: bool;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v591: R<2>;
	let mut v579: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v598: R<1>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v592: R<2>;
	let mut v604: bool;
	let mut v606: R<2>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v628: R<2>;
	let mut v616: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<1>;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v629: R<2>;
	let mut v641: bool;
	let mut v643: R<2>;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v657: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v665: R<2>;
	let mut v653: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v672: R<1>;
	let mut v674: R<2>;
	let mut v677: R<2>;
	let mut v666: R<2>;
	let mut v678: bool;
	let mut v680: R<2>;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v689: R<2>;
	let mut v692: R<2>;
	let mut v694: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v702: R<2>;
	let mut v690: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v709: R<1>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v703: R<2>;
	let mut v715: bool;
	let mut v717: R<2>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v739: R<2>;
	let mut v727: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v746: R<1>;
	let mut v748: R<2>;
	let mut v751: R<2>;
	let mut v740: R<2>;
	let mut v752: bool;
	let mut v754: R<2>;
	let mut v756: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v763: R<2>;
	let mut v766: R<2>;
	let mut v768: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v776: R<2>;
	let mut v764: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<1>;
	let mut v785: R<2>;
	let mut v788: R<2>;
	let mut v777: R<2>;
	let mut v789: bool;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	'b5: {
		v21 = k;
		v29 = 0u64;
		v48 = (l64(a0)[first(&v21) & 7] as u64);
		v50 = eq64(a0, splat64(v48 as u64));
		v51 = bic_r(v21, v50);
		v52 = any(&v51);
		if v52 {
			'b6: {
				v54 = lda_u64(a0, v21);
				v55 = i6bd72d32b6298204(cx, fp.wrapping_add(6656), v21, v54, a1);
				v57 = lda_u64_o(add64(v55, splat64(16u64 as u64)), v21);
				v58 = add64(a0, splat64(168u64 as u64));
				v59 = lda_u64(v58, v21);
				v61 = lda_u32_o(add64(v59, splat64(0u64 as u64)), v21);
				v63 = lo::<1, 2>(shr64(v57, (32u64 as u32) % 64));
				v65 = ceq_r(v61, v63);
				v66 = and_r(v21, v65);
				v67 = bic_r(v21, v65);
				v68 = any(&v66);
				if v68 {
					v75 = lda_u64(add64(a0, splat64(8u64 as u64)), v66);
					v76 = lda_u64(v58, v66);
					v78 = lda_u32_o(add64(v76, splat64(4u64 as u64)), v66);
					v80 = sub64(v75, cat_w(v78, R([vdupq_n_u32(0); 1])));
					v83 = v80;
					break 'b6;
				} else {
					v83 = splat64(v29 as u64);
					break 'b6;
				}
			}
			'b11: {
				v84 = any(&v67);
				if v84 {
					'b14: {
						v86 = lda_u64(v58, v67);
						v88 = lda_u32_o(add64(v86, splat64(0u64 as u64)), v67);
						v90 = ceq_r(v88, splat(0u32 as u32));
						v91 = bic_r(v67, v90);
						v92 = any(&v91);
						if v92 {
							'b15: {
								v100 = lda_u64(v58, v91);
								v102 = lda_u32_o(add64(v100, splat64(8u64 as u64)), v91);
								v104 = ceq_r(v102, v63);
								v105 = and_r(v91, v104);
								v106 = bic_r(v91, v104);
								v107 = any(&v105);
								if v107 {
									v114 = lda_u64(add64(a0, splat64(16u64 as u64)), v105);
									v115 = lda_u64(v58, v105);
									v117 = lda_u32_o(add64(v115, splat64(12u64 as u64)), v105);
									v119 = sub64(v114, cat_w(v117, R([vdupq_n_u32(0); 1])));
									v122 = v119;
									break 'b15;
								} else {
									v122 = splat64(v29 as u64);
									break 'b15;
								}
							}
							'b20: {
								v123 = any(&v106);
								if v123 {
									'b23: {
										v125 = lda_u64(v58, v106);
										v127 = lda_u32_o(add64(v125, splat64(8u64 as u64)), v106);
										v129 = ceq_r(v127, splat(0u32 as u32));
										v130 = bic_r(v106, v129);
										v131 = any(&v130);
										if v131 {
											'b24: {
												v137 = lda_u64(v58, v130);
												v139 = lda_u32_o(add64(v137, splat64(16u64 as u64)), v130);
												v141 = ceq_r(v139, v63);
												v142 = and_r(v130, v141);
												v143 = bic_r(v130, v141);
												v144 = any(&v142);
												if v144 {
													v151 = lda_u64(add64(a0, splat64(24u64 as u64)), v142);
													v152 = lda_u64(v58, v142);
													v154 = lda_u32_o(add64(v152, splat64(20u64 as u64)), v142);
													v156 = sub64(v151, cat_w(v154, R([vdupq_n_u32(0); 1])));
													v159 = v156;
													break 'b24;
												} else {
													v159 = splat64(v29 as u64);
													break 'b24;
												}
											}
											'b29: {
												v160 = any(&v143);
												if v160 {
													'b32: {
														v162 = lda_u64(v58, v143);
														v164 = lda_u32_o(add64(v162, splat64(16u64 as u64)), v143);
														v166 = ceq_r(v164, splat(0u32 as u32));
														v167 = bic_r(v143, v166);
														v168 = any(&v167);
														if v168 {
															'b33: {
																v174 = lda_u64(v58, v167);
																v176 = lda_u32_o(add64(v174, splat64(24u64 as u64)), v167);
																v178 = ceq_r(v176, v63);
																v179 = and_r(v167, v178);
																v180 = bic_r(v167, v178);
																v181 = any(&v179);
																if v181 {
																	v188 = lda_u64(add64(a0, splat64(32u64 as u64)), v179);
																	v189 = lda_u64(v58, v179);
																	v191 = lda_u32_o(add64(v189, splat64(28u64 as u64)), v179);
																	v193 = sub64(v188, cat_w(v191, R([vdupq_n_u32(0); 1])));
																	v196 = v193;
																	break 'b33;
																} else {
																	v196 = splat64(v29 as u64);
																	break 'b33;
																}
															}
															'b38: {
																v197 = any(&v180);
																if v197 {
																	'b41: {
																		v199 = lda_u64(v58, v180);
																		v201 = lda_u32_o(add64(v199, splat64(24u64 as u64)), v180);
																		v203 = ceq_r(v201, splat(0u32 as u32));
																		v204 = bic_r(v180, v203);
																		v205 = any(&v204);
																		if v205 {
																			'b42: {
																				v211 = lda_u64(v58, v204);
																				v213 = lda_u32_o(add64(v211, splat64(32u64 as u64)), v204);
																				v215 = ceq_r(v213, v63);
																				v216 = and_r(v204, v215);
																				v217 = bic_r(v204, v215);
																				v218 = any(&v216);
																				if v218 {
																					v225 = lda_u64(add64(a0, splat64(40u64 as u64)), v216);
																					v226 = lda_u64(v58, v216);
																					v228 = lda_u32_o(add64(v226, splat64(36u64 as u64)), v216);
																					v230 = sub64(v225, cat_w(v228, R([vdupq_n_u32(0); 1])));
																					v233 = v230;
																					break 'b42;
																				} else {
																					v233 = splat64(v29 as u64);
																					break 'b42;
																				}
																			}
																			'b47: {
																				v234 = any(&v217);
																				if v234 {
																					'b50: {
																						v236 = lda_u64(v58, v217);
																						v238 = lda_u32_o(add64(v236, splat64(32u64 as u64)), v217);
																						v240 = ceq_r(v238, splat(0u32 as u32));
																						v241 = bic_r(v217, v240);
																						v242 = any(&v241);
																						if v242 {
																							'b51: {
																								v248 = lda_u64(v58, v241);
																								v250 = lda_u32_o(add64(v248, splat64(40u64 as u64)), v241);
																								v252 = ceq_r(v250, v63);
																								v253 = and_r(v241, v252);
																								v254 = bic_r(v241, v252);
																								v255 = any(&v253);
																								if v255 {
																									v262 = lda_u64(add64(a0, splat64(48u64 as u64)), v253);
																									v263 = lda_u64(v58, v253);
																									v265 = lda_u32_o(add64(v263, splat64(44u64 as u64)), v253);
																									v267 = sub64(v262, cat_w(v265, R([vdupq_n_u32(0); 1])));
																									v270 = v267;
																									break 'b51;
																								} else {
																									v270 = splat64(v29 as u64);
																									break 'b51;
																								}
																							}
																							'b56: {
																								v271 = any(&v254);
																								if v271 {
																									'b59: {
																										v273 = lda_u64(v58, v254);
																										v275 = lda_u32_o(add64(v273, splat64(40u64 as u64)), v254);
																										v277 = ceq_r(v275, splat(0u32 as u32));
																										v278 = bic_r(v254, v277);
																										v279 = any(&v278);
																										if v279 {
																											'b60: {
																												v285 = lda_u64(v58, v278);
																												v287 = lda_u32_o(add64(v285, splat64(48u64 as u64)), v278);
																												v289 = ceq_r(v287, v63);
																												v290 = and_r(v278, v289);
																												v291 = bic_r(v278, v289);
																												v292 = any(&v290);
																												if v292 {
																													v299 = lda_u64(add64(a0, splat64(56u64 as u64)), v290);
																													v300 = lda_u64(v58, v290);
																													v302 = lda_u32_o(add64(v300, splat64(52u64 as u64)), v290);
																													v304 = sub64(v299, cat_w(v302, R([vdupq_n_u32(0); 1])));
																													v307 = v304;
																													break 'b60;
																												} else {
																													v307 = splat64(v29 as u64);
																													break 'b60;
																												}
																											}
																											'b65: {
																												v308 = any(&v291);
																												if v308 {
																													'b68: {
																														v310 = lda_u64(v58, v291);
																														v312 = lda_u32_o(add64(v310, splat64(48u64 as u64)), v291);
																														v314 = ceq_r(v312, splat(0u32 as u32));
																														v315 = bic_r(v291, v314);
																														v316 = any(&v315);
																														if v316 {
																															'b69: {
																																v322 = lda_u64(v58, v315);
																																v324 = lda_u32_o(add64(v322, splat64(56u64 as u64)), v315);
																																v326 = ceq_r(v324, v63);
																																v327 = and_r(v315, v326);
																																v328 = bic_r(v315, v326);
																																v329 = any(&v327);
																																if v329 {
																																	v336 = lda_u64(add64(a0, splat64(64u64 as u64)), v327);
																																	v337 = lda_u64(v58, v327);
																																	v339 = lda_u32_o(add64(v337, splat64(60u64 as u64)), v327);
																																	v341 = sub64(v336, cat_w(v339, R([vdupq_n_u32(0); 1])));
																																	v344 = v341;
																																	break 'b69;
																																} else {
																																	v344 = splat64(v29 as u64);
																																	break 'b69;
																																}
																															}
																															'b74: {
																																v345 = any(&v328);
																																if v345 {
																																	'b77: {
																																		v347 = lda_u64(v58, v328);
																																		v349 = lda_u32_o(add64(v347, splat64(56u64 as u64)), v328);
																																		v351 = ceq_r(v349, splat(0u32 as u32));
																																		v352 = bic_r(v328, v351);
																																		v353 = any(&v352);
																																		if v353 {
																																			'b78: {
																																				v359 = lda_u64(v58, v352);
																																				v361 = lda_u32_o(add64(v359, splat64(64u64 as u64)), v352);
																																				v363 = ceq_r(v361, v63);
																																				v364 = and_r(v352, v363);
																																				v365 = bic_r(v352, v363);
																																				v366 = any(&v364);
																																				if v366 {
																																					v373 = lda_u64(add64(a0, splat64(72u64 as u64)), v364);
																																					v374 = lda_u64(v58, v364);
																																					v376 = lda_u32_o(add64(v374, splat64(68u64 as u64)), v364);
																																					v378 = sub64(v373, cat_w(v376, R([vdupq_n_u32(0); 1])));
																																					v381 = v378;
																																					break 'b78;
																																				} else {
																																					v381 = splat64(v29 as u64);
																																					break 'b78;
																																				}
																																			}
																																			'b83: {
																																				v382 = any(&v365);
																																				if v382 {
																																					'b86: {
																																						v384 = lda_u64(v58, v365);
																																						v386 = lda_u32_o(add64(v384, splat64(64u64 as u64)), v365);
																																						v388 = ceq_r(v386, splat(0u32 as u32));
																																						v389 = bic_r(v365, v388);
																																						v390 = any(&v389);
																																						if v390 {
																																							'b87: {
																																								v396 = lda_u64(v58, v389);
																																								v398 = lda_u32_o(add64(v396, splat64(72u64 as u64)), v389);
																																								v400 = ceq_r(v398, v63);
																																								v401 = and_r(v389, v400);
																																								v402 = bic_r(v389, v400);
																																								v403 = any(&v401);
																																								if v403 {
																																									v410 = lda_u64(add64(a0, splat64(80u64 as u64)), v401);
																																									v411 = lda_u64(v58, v401);
																																									v413 = lda_u32_o(add64(v411, splat64(76u64 as u64)), v401);
																																									v415 = sub64(v410, cat_w(v413, R([vdupq_n_u32(0); 1])));
																																									v418 = v415;
																																									break 'b87;
																																								} else {
																																									v418 = splat64(v29 as u64);
																																									break 'b87;
																																								}
																																							}
																																							'b92: {
																																								v419 = any(&v402);
																																								if v419 {
																																									'b95: {
																																										v421 = lda_u64(v58, v402);
																																										v423 = lda_u32_o(add64(v421, splat64(72u64 as u64)), v402);
																																										v425 = ceq_r(v423, splat(0u32 as u32));
																																										v426 = bic_r(v402, v425);
																																										v427 = any(&v426);
																																										if v427 {
																																											'b96: {
																																												v433 = lda_u64(v58, v426);
																																												v435 = lda_u32_o(add64(v433, splat64(80u64 as u64)), v426);
																																												v437 = ceq_r(v435, v63);
																																												v438 = and_r(v426, v437);
																																												v439 = bic_r(v426, v437);
																																												v440 = any(&v438);
																																												if v440 {
																																													v447 = lda_u64(add64(a0, splat64(88u64 as u64)), v438);
																																													v448 = lda_u64(v58, v438);
																																													v450 = lda_u32_o(add64(v448, splat64(84u64 as u64)), v438);
																																													v452 = sub64(v447, cat_w(v450, R([vdupq_n_u32(0); 1])));
																																													v455 = v452;
																																													break 'b96;
																																												} else {
																																													v455 = splat64(v29 as u64);
																																													break 'b96;
																																												}
																																											}
																																											'b101: {
																																												v456 = any(&v439);
																																												if v456 {
																																													'b104: {
																																														v458 = lda_u64(v58, v439);
																																														v460 = lda_u32_o(add64(v458, splat64(80u64 as u64)), v439);
																																														v462 = ceq_r(v460, splat(0u32 as u32));
																																														v463 = bic_r(v439, v462);
																																														v464 = any(&v463);
																																														if v464 {
																																															'b105: {
																																																v470 = lda_u64(v58, v463);
																																																v472 = lda_u32_o(add64(v470, splat64(88u64 as u64)), v463);
																																																v474 = ceq_r(v472, v63);
																																																v475 = and_r(v463, v474);
																																																v476 = bic_r(v463, v474);
																																																v477 = any(&v475);
																																																if v477 {
																																																	v484 = lda_u64(add64(a0, splat64(96u64 as u64)), v475);
																																																	v485 = lda_u64(v58, v475);
																																																	v487 = lda_u32_o(add64(v485, splat64(92u64 as u64)), v475);
																																																	v489 = sub64(v484, cat_w(v487, R([vdupq_n_u32(0); 1])));
																																																	v492 = v489;
																																																	break 'b105;
																																																} else {
																																																	v492 = splat64(v29 as u64);
																																																	break 'b105;
																																																}
																																															}
																																															'b110: {
																																																v493 = any(&v476);
																																																if v493 {
																																																	'b113: {
																																																		v495 = lda_u64(v58, v476);
																																																		v497 = lda_u32_o(add64(v495, splat64(88u64 as u64)), v476);
																																																		v499 = ceq_r(v497, splat(0u32 as u32));
																																																		v500 = bic_r(v476, v499);
																																																		v501 = any(&v500);
																																																		if v501 {
																																																			'b114: {
																																																				v507 = lda_u64(v58, v500);
																																																				v509 = lda_u32_o(add64(v507, splat64(96u64 as u64)), v500);
																																																				v511 = ceq_r(v509, v63);
																																																				v512 = and_r(v500, v511);
																																																				v513 = bic_r(v500, v511);
																																																				v514 = any(&v512);
																																																				if v514 {
																																																					v521 = lda_u64(add64(a0, splat64(104u64 as u64)), v512);
																																																					v522 = lda_u64(v58, v512);
																																																					v524 = lda_u32_o(add64(v522, splat64(100u64 as u64)), v512);
																																																					v526 = sub64(v521, cat_w(v524, R([vdupq_n_u32(0); 1])));
																																																					v529 = v526;
																																																					break 'b114;
																																																				} else {
																																																					v529 = splat64(v29 as u64);
																																																					break 'b114;
																																																				}
																																																			}
																																																			'b119: {
																																																				v530 = any(&v513);
																																																				if v530 {
																																																					'b122: {
																																																						v532 = lda_u64(v58, v513);
																																																						v534 = lda_u32_o(add64(v532, splat64(96u64 as u64)), v513);
																																																						v536 = ceq_r(v534, splat(0u32 as u32));
																																																						v537 = bic_r(v513, v536);
																																																						v538 = any(&v537);
																																																						if v538 {
																																																							'b123: {
																																																								v544 = lda_u64(v58, v537);
																																																								v546 = lda_u32_o(add64(v544, splat64(104u64 as u64)), v537);
																																																								v548 = ceq_r(v546, v63);
																																																								v549 = and_r(v537, v548);
																																																								v550 = bic_r(v537, v548);
																																																								v551 = any(&v549);
																																																								if v551 {
																																																									v558 = lda_u64(add64(a0, splat64(112u64 as u64)), v549);
																																																									v559 = lda_u64(v58, v549);
																																																									v561 = lda_u32_o(add64(v559, splat64(108u64 as u64)), v549);
																																																									v563 = sub64(v558, cat_w(v561, R([vdupq_n_u32(0); 1])));
																																																									v566 = v563;
																																																									break 'b123;
																																																								} else {
																																																									v566 = splat64(v29 as u64);
																																																									break 'b123;
																																																								}
																																																							}
																																																							'b128: {
																																																								v567 = any(&v550);
																																																								if v567 {
																																																									'b131: {
																																																										v569 = lda_u64(v58, v550);
																																																										v571 = lda_u32_o(add64(v569, splat64(104u64 as u64)), v550);
																																																										v573 = ceq_r(v571, splat(0u32 as u32));
																																																										v574 = bic_r(v550, v573);
																																																										v575 = any(&v574);
																																																										if v575 {
																																																											'b132: {
																																																												v581 = lda_u64(v58, v574);
																																																												v583 = lda_u32_o(add64(v581, splat64(112u64 as u64)), v574);
																																																												v585 = ceq_r(v583, v63);
																																																												v586 = and_r(v574, v585);
																																																												v587 = bic_r(v574, v585);
																																																												v588 = any(&v586);
																																																												if v588 {
																																																													v595 = lda_u64(add64(a0, splat64(120u64 as u64)), v586);
																																																													v596 = lda_u64(v58, v586);
																																																													v598 = lda_u32_o(add64(v596, splat64(116u64 as u64)), v586);
																																																													v600 = sub64(v595, cat_w(v598, R([vdupq_n_u32(0); 1])));
																																																													v603 = v600;
																																																													break 'b132;
																																																												} else {
																																																													v603 = splat64(v29 as u64);
																																																													break 'b132;
																																																												}
																																																											}
																																																											'b137: {
																																																												v604 = any(&v587);
																																																												if v604 {
																																																													'b140: {
																																																														v606 = lda_u64(v58, v587);
																																																														v608 = lda_u32_o(add64(v606, splat64(112u64 as u64)), v587);
																																																														v610 = ceq_r(v608, splat(0u32 as u32));
																																																														v611 = bic_r(v587, v610);
																																																														v612 = any(&v611);
																																																														if v612 {
																																																															'b141: {
																																																																v618 = lda_u64(v58, v611);
																																																																v620 = lda_u32_o(add64(v618, splat64(120u64 as u64)), v611);
																																																																v622 = ceq_r(v620, v63);
																																																																v623 = and_r(v611, v622);
																																																																v624 = bic_r(v611, v622);
																																																																v625 = any(&v623);
																																																																if v625 {
																																																																	v632 = lda_u64(add64(a0, splat64(128u64 as u64)), v623);
																																																																	v633 = lda_u64(v58, v623);
																																																																	v635 = lda_u32_o(add64(v633, splat64(124u64 as u64)), v623);
																																																																	v637 = sub64(v632, cat_w(v635, R([vdupq_n_u32(0); 1])));
																																																																	v640 = v637;
																																																																	break 'b141;
																																																																} else {
																																																																	v640 = splat64(v29 as u64);
																																																																	break 'b141;
																																																																}
																																																															}
																																																															'b146: {
																																																																v641 = any(&v624);
																																																																if v641 {
																																																																	'b149: {
																																																																		v643 = lda_u64(v58, v624);
																																																																		v645 = lda_u32_o(add64(v643, splat64(120u64 as u64)), v624);
																																																																		v647 = ceq_r(v645, splat(0u32 as u32));
																																																																		v648 = bic_r(v624, v647);
																																																																		v649 = any(&v648);
																																																																		if v649 {
																																																																			'b150: {
																																																																				v655 = lda_u64(v58, v648);
																																																																				v657 = lda_u32_o(add64(v655, splat64(128u64 as u64)), v648);
																																																																				v659 = ceq_r(v657, v63);
																																																																				v660 = and_r(v648, v659);
																																																																				v661 = bic_r(v648, v659);
																																																																				v662 = any(&v660);
																																																																				if v662 {
																																																																					v669 = lda_u64(add64(a0, splat64(136u64 as u64)), v660);
																																																																					v670 = lda_u64(v58, v660);
																																																																					v672 = lda_u32_o(add64(v670, splat64(132u64 as u64)), v660);
																																																																					v674 = sub64(v669, cat_w(v672, R([vdupq_n_u32(0); 1])));
																																																																					v677 = v674;
																																																																					break 'b150;
																																																																				} else {
																																																																					v677 = splat64(v29 as u64);
																																																																					break 'b150;
																																																																				}
																																																																			}
																																																																			'b155: {
																																																																				v678 = any(&v661);
																																																																				if v678 {
																																																																					'b158: {
																																																																						v680 = lda_u64(v58, v661);
																																																																						v682 = lda_u32_o(add64(v680, splat64(128u64 as u64)), v661);
																																																																						v684 = ceq_r(v682, splat(0u32 as u32));
																																																																						v685 = bic_r(v661, v684);
																																																																						v686 = any(&v685);
																																																																						if v686 {
																																																																							'b159: {
																																																																								v692 = lda_u64(v58, v685);
																																																																								v694 = lda_u32_o(add64(v692, splat64(136u64 as u64)), v685);
																																																																								v696 = ceq_r(v694, v63);
																																																																								v697 = and_r(v685, v696);
																																																																								v698 = bic_r(v685, v696);
																																																																								v699 = any(&v697);
																																																																								if v699 {
																																																																									v706 = lda_u64(add64(a0, splat64(144u64 as u64)), v697);
																																																																									v707 = lda_u64(v58, v697);
																																																																									v709 = lda_u32_o(add64(v707, splat64(140u64 as u64)), v697);
																																																																									v711 = sub64(v706, cat_w(v709, R([vdupq_n_u32(0); 1])));
																																																																									v714 = v711;
																																																																									break 'b159;
																																																																								} else {
																																																																									v714 = splat64(v29 as u64);
																																																																									break 'b159;
																																																																								}
																																																																							}
																																																																							'b164: {
																																																																								v715 = any(&v698);
																																																																								if v715 {
																																																																									'b167: {
																																																																										v717 = lda_u64(v58, v698);
																																																																										v719 = lda_u32_o(add64(v717, splat64(136u64 as u64)), v698);
																																																																										v721 = ceq_r(v719, splat(0u32 as u32));
																																																																										v722 = bic_r(v698, v721);
																																																																										v723 = any(&v722);
																																																																										if v723 {
																																																																											'b168: {
																																																																												v729 = lda_u64(v58, v722);
																																																																												v731 = lda_u32_o(add64(v729, splat64(144u64 as u64)), v722);
																																																																												v733 = ceq_r(v731, v63);
																																																																												v734 = and_r(v722, v733);
																																																																												v735 = bic_r(v722, v733);
																																																																												v736 = any(&v734);
																																																																												if v736 {
																																																																													v743 = lda_u64(add64(a0, splat64(152u64 as u64)), v734);
																																																																													v744 = lda_u64(v58, v734);
																																																																													v746 = lda_u32_o(add64(v744, splat64(148u64 as u64)), v734);
																																																																													v748 = sub64(v743, cat_w(v746, R([vdupq_n_u32(0); 1])));
																																																																													v751 = v748;
																																																																													break 'b168;
																																																																												} else {
																																																																													v751 = splat64(v29 as u64);
																																																																													break 'b168;
																																																																												}
																																																																											}
																																																																											'b173: {
																																																																												v752 = any(&v735);
																																																																												if v752 {
																																																																													'b176: {
																																																																														v754 = lda_u64(v58, v735);
																																																																														v756 = lda_u32_o(add64(v754, splat64(144u64 as u64)), v735);
																																																																														v758 = ceq_r(v756, splat(0u32 as u32));
																																																																														v759 = bic_r(v735, v758);
																																																																														v760 = any(&v759);
																																																																														if v760 {
																																																																															'b177: {
																																																																																v766 = lda_u64(v58, v759);
																																																																																v768 = lda_u32_o(add64(v766, splat64(152u64 as u64)), v759);
																																																																																v770 = ceq_r(v768, v63);
																																																																																v771 = and_r(v759, v770);
																																																																																v772 = bic_r(v759, v770);
																																																																																v773 = any(&v771);
																																																																																if v773 {
																																																																																	v780 = lda_u64(add64(a0, splat64(160u64 as u64)), v771);
																																																																																	v781 = lda_u64(v58, v771);
																																																																																	v783 = lda_u32_o(add64(v781, splat64(156u64 as u64)), v771);
																																																																																	v785 = sub64(v780, cat_w(v783, R([vdupq_n_u32(0); 1])));
																																																																																	v788 = v785;
																																																																																	break 'b177;
																																																																																} else {
																																																																																	v788 = splat64(v29 as u64);
																																																																																	break 'b177;
																																																																																}
																																																																															}
																																																																															'b180: {
																																																																																v789 = any(&v772);
																																																																																if v789 {
																																																																																	v791 = bsl_w(v772, splat64(0u64 as u64), v788);
																																																																																	v794 = v791;
																																																																																	break 'b180;
																																																																																} else {
																																																																																	v794 = v788;
																																																																																	break 'b180;
																																																																																}
																																																																															}
																																																																															v795 = bsl_w(v759, v794, splat64(0u64 as u64));
																																																																															v776 = v795;
																																																																															break 'b176;
																																																																														} else {
																																																																															v776 = splat64(0u64 as u64);
																																																																															break 'b176;
																																																																														}
																																																																													}
																																																																													v777 = bsl_w(v735, v776, v751);
																																																																													v763 = v777;
																																																																													break 'b173;
																																																																												} else {
																																																																													v763 = v751;
																																																																													break 'b173;
																																																																												}
																																																																											}
																																																																											v764 = bsl_w(v722, v763, splat64(0u64 as u64));
																																																																											v739 = v764;
																																																																											break 'b167;
																																																																										} else {
																																																																											v739 = splat64(0u64 as u64);
																																																																											break 'b167;
																																																																										}
																																																																									}
																																																																									v740 = bsl_w(v698, v739, v714);
																																																																									v726 = v740;
																																																																									break 'b164;
																																																																								} else {
																																																																									v726 = v714;
																																																																									break 'b164;
																																																																								}
																																																																							}
																																																																							v727 = bsl_w(v685, v726, splat64(0u64 as u64));
																																																																							v702 = v727;
																																																																							break 'b158;
																																																																						} else {
																																																																							v702 = splat64(0u64 as u64);
																																																																							break 'b158;
																																																																						}
																																																																					}
																																																																					v703 = bsl_w(v661, v702, v677);
																																																																					v689 = v703;
																																																																					break 'b155;
																																																																				} else {
																																																																					v689 = v677;
																																																																					break 'b155;
																																																																				}
																																																																			}
																																																																			v690 = bsl_w(v648, v689, splat64(0u64 as u64));
																																																																			v665 = v690;
																																																																			break 'b149;
																																																																		} else {
																																																																			v665 = splat64(0u64 as u64);
																																																																			break 'b149;
																																																																		}
																																																																	}
																																																																	v666 = bsl_w(v624, v665, v640);
																																																																	v652 = v666;
																																																																	break 'b146;
																																																																} else {
																																																																	v652 = v640;
																																																																	break 'b146;
																																																																}
																																																															}
																																																															v653 = bsl_w(v611, v652, splat64(0u64 as u64));
																																																															v628 = v653;
																																																															break 'b140;
																																																														} else {
																																																															v628 = splat64(0u64 as u64);
																																																															break 'b140;
																																																														}
																																																													}
																																																													v629 = bsl_w(v587, v628, v603);
																																																													v615 = v629;
																																																													break 'b137;
																																																												} else {
																																																													v615 = v603;
																																																													break 'b137;
																																																												}
																																																											}
																																																											v616 = bsl_w(v574, v615, splat64(0u64 as u64));
																																																											v591 = v616;
																																																											break 'b131;
																																																										} else {
																																																											v591 = splat64(0u64 as u64);
																																																											break 'b131;
																																																										}
																																																									}
																																																									v592 = bsl_w(v550, v591, v566);
																																																									v578 = v592;
																																																									break 'b128;
																																																								} else {
																																																									v578 = v566;
																																																									break 'b128;
																																																								}
																																																							}
																																																							v579 = bsl_w(v537, v578, splat64(0u64 as u64));
																																																							v554 = v579;
																																																							break 'b122;
																																																						} else {
																																																							v554 = splat64(0u64 as u64);
																																																							break 'b122;
																																																						}
																																																					}
																																																					v555 = bsl_w(v513, v554, v529);
																																																					v541 = v555;
																																																					break 'b119;
																																																				} else {
																																																					v541 = v529;
																																																					break 'b119;
																																																				}
																																																			}
																																																			v542 = bsl_w(v500, v541, splat64(0u64 as u64));
																																																			v517 = v542;
																																																			break 'b113;
																																																		} else {
																																																			v517 = splat64(0u64 as u64);
																																																			break 'b113;
																																																		}
																																																	}
																																																	v518 = bsl_w(v476, v517, v492);
																																																	v504 = v518;
																																																	break 'b110;
																																																} else {
																																																	v504 = v492;
																																																	break 'b110;
																																																}
																																															}
																																															v505 = bsl_w(v463, v504, splat64(0u64 as u64));
																																															v480 = v505;
																																															break 'b104;
																																														} else {
																																															v480 = splat64(0u64 as u64);
																																															break 'b104;
																																														}
																																													}
																																													v481 = bsl_w(v439, v480, v455);
																																													v467 = v481;
																																													break 'b101;
																																												} else {
																																													v467 = v455;
																																													break 'b101;
																																												}
																																											}
																																											v468 = bsl_w(v426, v467, splat64(0u64 as u64));
																																											v443 = v468;
																																											break 'b95;
																																										} else {
																																											v443 = splat64(0u64 as u64);
																																											break 'b95;
																																										}
																																									}
																																									v444 = bsl_w(v402, v443, v418);
																																									v430 = v444;
																																									break 'b92;
																																								} else {
																																									v430 = v418;
																																									break 'b92;
																																								}
																																							}
																																							v431 = bsl_w(v389, v430, splat64(0u64 as u64));
																																							v406 = v431;
																																							break 'b86;
																																						} else {
																																							v406 = splat64(0u64 as u64);
																																							break 'b86;
																																						}
																																					}
																																					v407 = bsl_w(v365, v406, v381);
																																					v393 = v407;
																																					break 'b83;
																																				} else {
																																					v393 = v381;
																																					break 'b83;
																																				}
																																			}
																																			v394 = bsl_w(v352, v393, splat64(0u64 as u64));
																																			v369 = v394;
																																			break 'b77;
																																		} else {
																																			v369 = splat64(0u64 as u64);
																																			break 'b77;
																																		}
																																	}
																																	v370 = bsl_w(v328, v369, v344);
																																	v356 = v370;
																																	break 'b74;
																																} else {
																																	v356 = v344;
																																	break 'b74;
																																}
																															}
																															v357 = bsl_w(v315, v356, splat64(0u64 as u64));
																															v332 = v357;
																															break 'b68;
																														} else {
																															v332 = splat64(0u64 as u64);
																															break 'b68;
																														}
																													}
																													v333 = bsl_w(v291, v332, v307);
																													v319 = v333;
																													break 'b65;
																												} else {
																													v319 = v307;
																													break 'b65;
																												}
																											}
																											v320 = bsl_w(v278, v319, splat64(0u64 as u64));
																											v295 = v320;
																											break 'b59;
																										} else {
																											v295 = splat64(0u64 as u64);
																											break 'b59;
																										}
																									}
																									v296 = bsl_w(v254, v295, v270);
																									v282 = v296;
																									break 'b56;
																								} else {
																									v282 = v270;
																									break 'b56;
																								}
																							}
																							v283 = bsl_w(v241, v282, splat64(0u64 as u64));
																							v258 = v283;
																							break 'b50;
																						} else {
																							v258 = splat64(0u64 as u64);
																							break 'b50;
																						}
																					}
																					v259 = bsl_w(v217, v258, v233);
																					v245 = v259;
																					break 'b47;
																				} else {
																					v245 = v233;
																					break 'b47;
																				}
																			}
																			v246 = bsl_w(v204, v245, splat64(0u64 as u64));
																			v221 = v246;
																			break 'b41;
																		} else {
																			v221 = splat64(0u64 as u64);
																			break 'b41;
																		}
																	}
																	v222 = bsl_w(v180, v221, v196);
																	v208 = v222;
																	break 'b38;
																} else {
																	v208 = v196;
																	break 'b38;
																}
															}
															v209 = bsl_w(v167, v208, splat64(0u64 as u64));
															v184 = v209;
															break 'b32;
														} else {
															v184 = splat64(0u64 as u64);
															break 'b32;
														}
													}
													v185 = bsl_w(v143, v184, v159);
													v171 = v185;
													break 'b29;
												} else {
													v171 = v159;
													break 'b29;
												}
											}
											v172 = bsl_w(v130, v171, splat64(0u64 as u64));
											v147 = v172;
											break 'b23;
										} else {
											v147 = splat64(0u64 as u64);
											break 'b23;
										}
									}
									v148 = bsl_w(v106, v147, v122);
									v134 = v148;
									break 'b20;
								} else {
									v134 = v122;
									break 'b20;
								}
							}
							v135 = bsl_w(v91, v134, splat64(0u64 as u64));
							v110 = v135;
							break 'b14;
						} else {
							v110 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					v111 = bsl_w(v67, v110, v83);
					v95 = v111;
					break 'b11;
				} else {
					v95 = v83;
					break 'b11;
				}
			}
			v98 = add64(v95, cat_w((lo::<1, 2>(v57)), R([vdupq_n_u32(0); 1])));
			v72 = v98;
			break 'b5;
		} else {
			v70 = i6c2029adf23c09f0(cx, fp.wrapping_add(0), v21, v48, a1);
			v72 = v70;
			break 'b5;
		}
	}
	return v72;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ac22a654674e8b7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v24: i32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v127: bool;
	let mut v136: R<1>;
	let mut v139: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	'b3: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v24 = 0i32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = add_r(a2, splat(12u32 as u32));
		v36 = add64(splat64(v29 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
		v37 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v3, v34), 1);
		v40 = ceq_r(and_r(v37, splat(536870912u32 as u32)), splat(0u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i5b8273eb52f2c67b(cx, fp.wrapping_add(12288), v41, a0, a1, a2, a3, a4, a5, false);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v14, splat(v15 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v3, v47);
		v50 = any(&v49);
		if v50 {
			v52 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v34), 1);
			v54 = and_r(R([{ let r = 0usize; vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
			v55 = add_r(a2, splat(4u32 as u32));
			v58 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v55), 1);
			v59 = i66bf22d8191d49a1(cx, fp.wrapping_add(12288), v49, v31, v58);
			v61 = ceq_r(v59, splat(4294967295u32 as u32));
			v62 = and_r(v49, v61);
			v63 = bsl_r(v62, splat(0u32 as u32), v48);
			v64 = orr_r(v47, v62);
			v65 = bic_r(v49, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v72 = ceq_r(v54, splat(2u32 as u32));
					v73 = and_r(v65, v72);
					v74 = any(&v73);
					if v74 {
						v77 = i5b8273eb52f2c67b(cx, fp.wrapping_add(12288), v73, a0, a1, a2, a3, a4, a5, true);
						v78 = bsl_r(v73, v77, v63);
						v79 = orr_r(v64, v73);
						(v82, v83) = (v79, v78);
						break 'b11;
					} else {
						(v82, v83) = (v64, v63);
						break 'b11;
					}
				}
				v84 = bic_r(v65, v82);
				v85 = any(&v84);
				if v85 {
					'b16: {
						v87 = i5b8273eb52f2c67b(cx, fp.wrapping_add(12288), v84, a0, a1, a2, a3, a4, a5, false);
						if a3 {
							v90 = cgt_r(v87, splat(0u32 as u32));
							v93 = v90;
							break 'b16;
						} else {
							v93 = splat(if a3 { u32::MAX } else { 0 });
							break 'b16;
						}
					}
					'b19: {
						v94 = v93;
						v95 = bic_r(v84, v94);
						v96 = any(&v95);
						if v96 {
							v98 = iac8d1bdfa7d957ac(cx, fp.wrapping_add(12288), v95, a0, a1, a2);
							v100 = bsl_r(v95, ceq_r(v98, R([vdupq_n_u32(0); 1])), v93);
							v103 = v100;
							break 'b19;
						} else {
							v103 = v93;
							break 'b19;
						}
					}
					v104 = v103;
					v105 = and_r(v84, v104);
					v106 = bsl_r(v105, v87, v83);
					v107 = orr_r(v82, v105);
					v108 = bic_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b26: {
							v112 = ceq_r(v54, splat(4u32 as u32));
							v113 = and_r(v108, v112);
							v114 = bic_r(v108, v112);
							v115 = any(&v113);
							if v115 {
								'b27: {
									v118 = idb14c22a65d09d86(cx, fp.wrapping_add(12288), v113, a0, a1, v59, 1u32, (1i64 as i32));
									v119 = i293374c3b903386d(cx, fp.wrapping_add(12288), v113, a0, a1, a2, v59, v118, 4294967295u32, 4294967295u32);
									v120 = ceq_r(v119, R([vdupq_n_u32(0); 1]));
									v121 = v120;
									v122 = and_r(v113, v121);
									v123 = any(&v122);
									if v123 {
										v129 = idb14c22a65d09d86(cx, fp.wrapping_add(12288), v122, a0, a1, v59, 0u32, (1i64 as i32));
										v130 = i293374c3b903386d(cx, fp.wrapping_add(12288), v122, a0, a1, a2, v59, v129, 4294967295u32, 4294967295u32);
										v132 = bsl_r(v122, ceq_r(v130, R([vdupq_n_u32(0); 1])), v120);
										v135 = v132;
										break 'b27;
									} else {
										v135 = v120;
										break 'b27;
									}
								}
								v136 = and_r(v135, splat(1));
								v126 = v136;
								break 'b26;
							} else {
								v126 = splat(v24 as u32);
								break 'b26;
							}
						}
						'b30: {
							v127 = any(&v114);
							if v127 {
								v139 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), a1), splat(2u32 as u32))));
								v146 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v114, v143), 1);
								v148 = i3d03c34cab75785f(cx, fp.wrapping_add(12288), v114, a0, a1, v59, v54, v146);
								v149 = i293374c3b903386d(cx, fp.wrapping_add(12288), v114, a0, a1, a2, v59, v148, 4294967295u32, 4294967295u32);
								v152 = bsl_r(v114, and_r(ceq_r(v149, R([vdupq_n_u32(0); 1])), splat(1)), v126);
								v155 = v152;
								break 'b30;
							} else {
								v155 = v126;
								break 'b30;
							}
						}
						'b33: {
							v157 = cne_r(v155, R([vdupq_n_u32(0); 1]));
							v158 = and_r(v108, v157);
							v159 = bic_r(v108, v157);
							v160 = any(&v158);
							if v160 {
								v162 = ie26a479735c171ba(cx, fp.wrapping_add(12288), v158, a0, a1, a2, splat(2147483647u32 as u32), splat((1i64 as i32) as u32), a4, a5, v87);
								v165 = v162;
								break 'b33;
							} else {
								v165 = splat(v15 as u32);
								break 'b33;
							}
						}
						v167 = bsl_r(v108, bsl_r(v159, v87, v165), v106);
						v69 = v167;
						break 'b8;
					} else {
						v69 = v106;
						break 'b8;
					}
				} else {
					v69 = v83;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = v48;
			break 'b8;
		}
	}
	return v69;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1add6fc62f5eb415(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v63: R<1>;
	let mut v54: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v63, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v77, 1, v2, a6);
		return ;
	} else {
		return ;
	}
}

/// `chg_parts`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b1e24dec48fdc97(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v56: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v76: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: bool;
	let mut v119: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v128: bool;
	let mut v92: u32;
	let mut v100: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v141: bool;
	let mut v81: bool;
	let mut v111: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v132: bool;
	let mut v167: u64;
	let mut v168: u32;
	let mut v202: u32;
	let mut v210: u32;
	let mut v188: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v229: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v234: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v625: u32;
	let mut v247: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: u32;
	let mut v260: R<1>;
	let mut v265: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v275: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<2>;
	let mut v633: u64;
	let mut v327: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v634: u64;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v635: u64;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v378: R<1>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v388: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v500: R<1>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v401: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v417: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v433: R<1>;
	let mut v440: R<1>;
	let mut v447: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v458: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v544: R<2>;
	let mut v545: R<1>;
	let mut v553: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v621: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v576: R<1>;
	let mut v579: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v491: R<1>;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v592: R<1>;
	let mut v594: R<2>;
	let mut v595: R<1>;
	'b4: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 1]);
		v18 = 0u32;
		v22 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v22);
		if v28 {
			v30 = 0u32;
			'l3: loop {
				v31 = 2u32.wrapping_mul(v25);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(3u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v56 = any(&v0);
				if v56 {
					v61 = v30.wrapping_add(1u32);
					if v56 {
						if ((v61 < v22)) {
							v30 = v61;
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
	'b12: {
		if v28 {
			v69 = 0u32;
			'l11: loop {
				'b19: {
					v71 = 2560u32.wrapping_add(24u32.wrapping_mul(v69));
					v75 = (((v23.wrapping_add(((v71.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v75 == 0u32);
					if v76 {
						v86 = (((v23.wrapping_add(((v71.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v87 = (v86 > 0u32);
						v90 = v87;
						break 'b19;
					} else {
						v90 = v76;
						break 'b19;
					}
				}
				'b28: {
					if v90 {
						v92 = 2u32.wrapping_mul(v25);
						v100 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v92.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v69))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v92.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v100))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v81 = any(&v0);
				if v81 {
					v111 = v69.wrapping_add(1u32);
					if v81 {
						if ((v111 < v22)) {
							v69 = v111;
							continue 'l11;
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
	}
	'b21: {
		if v28 {
			v119 = 0u32;
			'l20: loop {
				'b29: {
					v121 = 2560u32.wrapping_add(24u32.wrapping_mul(v119));
					v125 = (((v23.wrapping_add(((v121.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v125 == 0u32);
					if v126 {
						v137 = (((v23.wrapping_add(((v121.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 > 0u32);
						v141 = v138;
						break 'b29;
					} else {
						v141 = v126;
						break 'b29;
					}
				}
				'b40: {
					if ((!v141)) {
						break 'b40;
					} else {
						'b48: {
							v145 = 2u32.wrapping_mul(v25);
							v153 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v119))) as u64))) as u64)) as *const u32).read_unaligned();
							v157 = (((v23.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v157 & 2u32)) != 0u32)) {
								v167 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v153))) as u64)));
								v168 = (((v167 as u64)) as *const u32).read_unaligned();
								(((v167 as u64)) as *mut u32).write_unaligned(((v168 | 8u32)));
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if ((((v157 & 1u32)) != 0u32)) {
							v182 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v153))) as u64)));
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							(((v182 as u64)) as *mut u32).write_unaligned(((v183 | 16u32)));
							break 'b40;
						} else {
							break 'b40;
						}
					}
				}
				v132 = any(&v0);
				if v132 {
					v188 = v119.wrapping_add(1u32);
					if v132 {
						if ((v188 < v22)) {
							v119 = v188;
							continue 'l20;
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				} else {
					break 'b21;
				}
			}
		} else {
			break 'b21;
		}
	}
	v128 = any(&v0);
	if v128 {
		if v128 {
			if v28 {
				(v198, v199, v200, v201) = (0u32, splat(0u32 as u32), splat(0u32 as u32), splat(v18 as u32));
				'l43: loop {
					'b55: {
						v202 = 2u32.wrapping_mul(v25);
						v210 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v202.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v210 != v198)) {
							(v217, v218, v219) = (v199, v200, v201);
							break 'b55;
						} else {
							v229 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v202.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v229 == 0u32)) {
								(v217, v218, v219) = (v199, v200, v201);
								break 'b55;
							} else {
								v234 = v202.wrapping_add(v22.wrapping_mul(3u32));
								v239 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v234.wrapping_add(v198))) as u64)));
								v240 = (((v239 as u64)) as *const u32).read_unaligned();
								if ((v240 != 4294967295u32)) {
									(v217, v218, v219) = (v199, v200, v201);
									break 'b55;
								} else {
									if v128 {
										(((v239 as u64)) as *mut u32).write_unaligned((words1(v199)[last(&v0)] as u32));
										v247 = v202.wrapping_add(v22.wrapping_mul(4u32));
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v247.wrapping_add(v198))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v199)[last(&v0)] as u32));
										v254 = add_r(v199, splat(1u32 as u32));
										v255 = add_r(v200, splat(1u32 as u32));
										v257 = v202.wrapping_add(v22.wrapping_mul(7u32));
										v260 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v200)));
										{ let i = words1(v260); stj_u32(v0, splat(v198 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v265 = v202.wrapping_add(v22.wrapping_mul(6u32));
										v270 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v265.wrapping_add(v198))) as u64)));
										v271 = (((v270 as u64)) as *const u32).read_unaligned();
										(((v270 as u64)) as *mut u32).write_unaligned(((v271 | 1u32)));
										v275 = v202.wrapping_add(v22.wrapping_mul(8u32));
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v198);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(1u32))) as u64))) as u64)) as *mut u32).write_unaligned(v198);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(2u32))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
										(v302, v303, v304, v305, v306) = (v0, splat(1u32 as u32), v254, v255, v201);
										'l70: loop {
											v307 = any(&v302);
											if v307 {
												v310 = cgt_r(v303, splat(0u32 as u32));
												v311 = and_r(v302, v310);
												v312 = any(&v311);
												if v312 {
													'b79: {
														v316 = mul_r(splat(4u32 as u32), sub_r(v303, splat(1u32 as u32)));
														v319 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), v316)));
														v322 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v319), 1);
														v323 = fla((fp as u64).wrapping_add(2304), 4);
														v633 = (fp as u64).wrapping_add(2304);
														v327 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(1u32 as u32)))));
														v329 = add64(splat64(v23 as u64), cat_w(v327, R([vdupq_n_u32(0); 1])));
														v330 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v327), 1);
														{ let v = v330; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v311, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v332 = fla((fp as u64).wrapping_add(2560), 4);
														v634 = (fp as u64).wrapping_add(2560);
														v336 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(2u32 as u32)))));
														v338 = add64(splat64(v23 as u64), cat_w(v336, R([vdupq_n_u32(0); 1])));
														v339 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v336), 1);
														{ let v = v339; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v311, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v341 = fla((fp as u64).wrapping_add(2816), 4);
														v635 = (fp as u64).wrapping_add(2816);
														v345 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(3u32 as u32)))));
														v347 = add64(splat64(v23 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
														v348 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v345), 1);
														{ let v = v348; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v311, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v350 = ic6fa5b9cc20f8de6(cx, fp.wrapping_add(4608), v311, splat64(a0 as u64), v633, v634, v635);
														v351 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														{ let i = words1(v327); stj_u32(v311, v351, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v353 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														{ let i = words1(v336); stj_u32(v311, v353, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v355 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														{ let i = words1(v345); stj_u32(v311, v355, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v358 = cne_r(v350, splat(4294967295u32 as u32));
														v359 = and_r(v311, v358);
														v360 = any(&v359);
														if v360 {
															'b80: {
																v364 = ceq_r(v350, v322);
																v365 = and_r(v359, v364);
																v366 = any(&v365);
																if v366 {
																	v378 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																	v380 = add64(splat64(v23 as u64), cat_w(v378, R([vdupq_n_u32(0); 1])));
																	v381 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v365, v378), 1);
																	{ let i = words1(v378); stj_u32(v365, orr_r(v381, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b80;
																} else {
																	break 'b80;
																}
															}
															'b87: {
																v388 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v234 as u32), v350)));
																v390 = add64(splat64(v23 as u64), cat_w(v388, R([vdupq_n_u32(0); 1])));
																v391 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v359, v388), 1);
																v393 = ceq_r(v391, splat(4294967295u32 as u32));
																v394 = and_r(v359, v393);
																v395 = bic_r(v359, v393);
																v396 = any(&v394);
																if v396 {
																	{ let i = words1(v388); stj_u32(v394, v304, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v401 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v350)));
																	{ let i = words1(v401); stj_u32(v394, v304, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v406 = bsl_r(v394, add_r(v304, splat(1u32 as u32)), v304);
																	v408 = bsl_r(v394, add_r(v305, splat(1u32 as u32)), v305);
																	v411 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v305)));
																	{ let i = words1(v411); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v417 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v350)));
																	v419 = add64(splat64(v23 as u64), cat_w(v417, R([vdupq_n_u32(0); 1])));
																	v420 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v394, v417), 1);
																	{ let i = words1(v417); stj_u32(v394, orr_r(v420, splat(1u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v423 = mul_r(splat(4u32 as u32), v303);
																	v426 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), v423)));
																	{ let i = words1(v426); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v433 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(1u32 as u32)))));
																	{ let i = words1(v433); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v440 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(2u32 as u32)))));
																	{ let i = words1(v440); stj_u32(v394, splat(0u32 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v447 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(3u32 as u32)))));
																	{ let i = words1(v447); stj_u32(v394, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v452 = bsl_r(v394, add_r(v303, splat(1u32 as u32)), v303);
																	(v455, v456, v457) = (v408, v452, v406);
																	break 'b87;
																} else {
																	(v455, v456, v457) = (v305, v303, v304);
																	break 'b87;
																}
															}
															v458 = any(&v395);
															if v458 {
																'b103: {
																	v462 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v350)));
																	v465 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v395, v462), 1);
																	v467 = cne_r(and_r(v465, splat(1u32 as u32)), splat(0u32 as u32));
																	v468 = v467;
																	v469 = and_r(v395, v468);
																	v470 = any(&v469);
																	if v470 {
																		v473 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v469, v388), 1);
																		v476 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
																		v479 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v469, v476), 1);
																		v481 = bsl_r(v469, clt_r(v473, v479), v467);
																		v484 = v481;
																		break 'b103;
																	} else {
																		v484 = v467;
																		break 'b103;
																	}
																}
																v485 = v484;
																v486 = and_r(v395, v485);
																v487 = any(&v486);
																if v487 {
																	v491 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
																	v493 = add64(splat64(v23 as u64), cat_w(v491, R([vdupq_n_u32(0); 1])));
																	v494 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v486, v388), 1);
																	{ let i = words1(v491); stj_u32(v486, v494, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v369, v370, v371, v372) = (v359, v455, v456, v457);
																	break 'b79;
																} else {
																	(v369, v370, v371, v372) = (v359, v455, v456, v457);
																	break 'b79;
																}
															} else {
																(v369, v370, v371, v372) = (v359, v455, v456, v457);
																break 'b79;
															}
														} else {
															(v369, v370, v371, v372) = (v3, v305, v303, v304);
															break 'b79;
														}
													}
													v373 = bic_r(v311, v369);
													v374 = any(&v373);
													if v374 {
														'b89: {
															v500 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
															v502 = add64(splat64(v23 as u64), cat_w(v500, R([vdupq_n_u32(0); 1])));
															v503 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v373, v500), 1);
															v506 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v234 as u32), v322)));
															v509 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v373, v506), 1);
															v511 = ceq_r(v503, v509);
															v512 = and_r(v373, v511);
															v513 = any(&v512);
															if v513 {
																(v527, v528, v529, v530) = (v512, v370, v306, splat(0u32 as u32));
																'l88: loop {
																	'b100: {
																		v531 = sub_r(v528, splat(1u32 as u32));
																		v532 = bsl_r(v527, v531, v528);
																		v535 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v531)));
																		v538 = ld_u32(base_on(&v527, 0u64.wrapping_add((v23 as u64))), ix_on(v527, v535), 1);
																		v539 = bsl_r(v527, v538, v529);
																		v542 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v539)));
																		v544 = add64(splat64(v23 as u64), cat_w(v542, R([vdupq_n_u32(0); 1])));
																		v545 = ld_u32(base_on(&v527, 0u64.wrapping_add((v23 as u64))), ix_on(v527, v542), 1);
																		{ let i = words1(v542); stj_u32(v527, and_r(v545, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v553 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v202.wrapping_add(v22.wrapping_mul(5u32)) as u32), v539)));
																		{ let i = words1(v553); stj_u32(v527, v322, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v558 = bsl_r(v527, add_r(v530, splat(1u32 as u32)), v530);
																		v559 = any(&v527);
																		if v559 {
																			v567 = cne_r(v539, v322);
																			v568 = and_r(v527, v567);
																			v569 = any(&v568);
																			if v569 {
																				(v527, v528, v529, v530) = (v568, v532, v539, v558);
																				continue 'l88;
																			} else {
																				break 'b100;
																			}
																		} else {
																			break 'b100;
																		}
																	}
																	'b108: {
																		v561 = cgt_r(v558, splat(1u32 as u32));
																		v562 = v561;
																		v563 = bic_r(v512, v562);
																		v564 = any(&v563);
																		if v564 {
																			v576 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																			v579 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v563, v576), 1);
																			v582 = bsl_r(v563, cne_r(and_r(v579, splat(2u32 as u32)), splat(0u32 as u32)), v561);
																			v585 = v582;
																			break 'b108;
																		} else {
																			v585 = v561;
																			break 'b108;
																		}
																	}
																	v586 = v585;
																	v587 = and_r(v512, v586);
																	v588 = any(&v587);
																	if v588 {
																		v592 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																		v594 = add64(splat64(v23 as u64), cat_w(v592, R([vdupq_n_u32(0); 1])));
																		v595 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v587, v592), 1);
																		{ let i = words1(v592); stj_u32(v587, orr_r(v595, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v518, v519) = (v532, v539);
																		break 'b89;
																	} else {
																		(v518, v519) = (v532, v539);
																		break 'b89;
																	}
																}
															} else {
																(v518, v519) = (v370, v306);
																break 'b89;
															}
														}
														v521 = bsl_r(v373, sub_r(v371, splat(1u32 as u32)), v371);
														v523 = cgt_r(v521, splat(0u32 as u32));
														v524 = and_r(v373, v523);
														v525 = any(&v524);
														if v525 {
															v604 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), mul_r(splat(4u32 as u32), sub_r(v521, splat(1u32 as u32))))));
															v607 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v604), 1);
															v608 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v500), 1);
															v611 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v607)));
															v613 = add64(splat64(v23 as u64), cat_w(v611, R([vdupq_n_u32(0); 1])));
															v614 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v611), 1);
															v616 = clt_r(v608, v614);
															v617 = and_r(v524, v616);
															v618 = any(&v617);
															if v618 {
																v621 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v617, v500), 1);
																{ let i = words1(v611); stj_u32(v617, v621, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
																continue 'l70;
															} else {
																(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
																continue 'l70;
															}
														} else {
															(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
															continue 'l70;
														}
													} else {
														(v302, v303, v304, v305, v306) = (v311, v371, v372, v370, v306);
														continue 'l70;
													}
												} else {
													(v217, v218, v219) = (v304, v305, v306);
													break 'b55;
												}
											} else {
												(v217, v218, v219) = (v304, v305, v306);
												break 'b55;
											}
										}
									} else {
										(v217, v218, v219) = (v199, v200, v201);
										break 'b55;
									}
								}
							}
						}
					}
					if v128 {
						v625 = v198.wrapping_add(1u32);
						if v128 {
							if ((v625 < v22)) {
								(v198, v199, v200, v201) = (v625, v217, v218, v219);
								continue 'l43;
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b981265469fcd28(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: i64;
	let mut v42: i32;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u64;
	let mut v115: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(((v22.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((v20.wrapping_add(((v22.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
		v31 = v26.wrapping_add(v30);
		v35 = (((v20.wrapping_add(((v22.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = v22.wrapping_add(80u32);
		v39 = (((v36 & ((!7u32)))) as i64);
		v42 = (((v20.wrapping_add(((v36 as u64))) as u64)) as *const i32).read_unaligned();
		v46 = (v39.wrapping_add((((v42 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
		v49 = (v35 as u64);
		v50 = v49.wrapping_add(1u64);
		v53 = cat_w(and_r((lo::<1, 2>(a2)), splat(v35 as u32)), R([vdupq_n_u32(0); 1]));
		if ((0u64 < v50)) {
			(v56, v57, v58, v59, v60) = (v3, v53, splat(v19 as u32), v8, 0u64);
			'l3: loop {
				'b9: {
					v63 = add_r(splat(v46 as u32), mul_r(splat(8u32 as u32), (lo::<1, 2>(v57))));
					v66 = ld_u32(base_on(&v56, 0u64.wrapping_add((v20 as u64))), ix_on(v56, v63), 1);
					v68 = ceq_r(v66, splat(0u32 as u32));
					v69 = and_r(v56, v68);
					v70 = bsl_r(v69, splat(4294967295u32 as u32), v58);
					v71 = orr_r(v59, v69);
					v72 = bic_r(v56, v71);
					v73 = any(&v72);
					if v73 {
						'b10: {
							v82 = sub_r(v66, splat(1u32 as u32));
							v83 = add_r(v63, splat(4u32 as u32));
							v86 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v72, v83), 1);
							v87 = ceq_r(v86, v48);
							v89 = and_r(v87, cge_r(v82, splat(v26 as u32)));
							v91 = and_r(v89, clt_r(v82, splat(v31 as u32)));
							v92 = v91;
							v93 = and_r(v72, v92);
							v94 = any(&v93);
							if v94 {
								v103 = iac8ae24a55684d6c(cx, fp.wrapping_add(4608), v93, a0, sub_r(v82, splat(v26 as u32)), a1);
								v104 = bsl_r(v93, v103, v91);
								v107 = v104;
								break 'b10;
							} else {
								v107 = v91;
								break 'b10;
							}
						}
						v108 = v107;
						v109 = and_r(v72, v108);
						v110 = bsl_r(v109, v82, v70);
						v111 = orr_r(v71, v109);
						(v97, v98) = (v111, v110);
						break 'b9;
					} else {
						(v97, v98) = (v71, v70);
						break 'b9;
					}
				}
				v99 = bic_r(v56, v97);
				v100 = any(&v99);
				if v100 {
					v113 = v60.wrapping_add(1u64);
					v115 = and_r(add64(v57, splat64(1u64 as u64)), splat64(v49 as u64));
					if v100 {
						if ((v113 < v50)) {
							(v56, v57, v58, v59, v60) = (v99, v115, v98, v97, v113);
							continue 'l3;
						} else {
							(v75, v76) = (v97, v98);
							break 'b4;
						}
					} else {
						(v75, v76) = (v97, v98);
						break 'b4;
					}
				} else {
					(v75, v76) = (v97, v98);
					break 'b4;
				}
			}
		} else {
			(v75, v76) = (v8, splat(v19 as u32));
			break 'b4;
		}
	}
	v77 = bic_r(v3, v75);
	return bsl_r(v77, splat(4294967295u32 as u32), v76);
}

/// `enc_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ba113903aedcdd5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v34: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v72: u32;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a2, splat(0u32 as u32));
			v19 = and_r(v2, v18);
			v20 = bic_r(v2, v19);
			v21 = any(&v20);
			if v21 {
				(v29, v30, v31) = (v20, 0u32, splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v32 = any(&v29);
						if v32 {
							v49 = clt_r(a1, splat(8u32 as u32));
							v50 = bic_r(v29, v49);
							v53 = clt_r(splat(v30 as u32), bsl_r(v50, splat(8u32 as u32), a1));
							v54 = and_r(v29, v53);
							v55 = any(&v54);
							if v55 {
								v58 = v31;
								v59 = bic_r(v54, v58);
								v63 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v30) as u64)) as u64)), v59);
								v67 = bsl_r(v54, orr_r(v31, ceq_r(v63, a2)), v31);
								v68 = bic_r(v54, v19);
								v69 = any(&v68);
								if v69 {
									v72 = v30.wrapping_add(1u32);
									(v29, v30, v31) = (v68, v72, v67);
									continue 'l6;
								} else {
									v34 = v67;
									break 'b11;
								}
							} else {
								v34 = v31;
								break 'b11;
							}
						} else {
							v34 = v31;
							break 'b11;
						}
					}
					v36 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
					v37 = bic_r(v20, v36);
					v39 = lda_u8(add64(a0, splat64(48u64 as u64)), v37);
					v42 = ceq_r(v39, splat(0u32 as u32));
					v43 = bic_r(v37, v42);
					v46 = bsl_r(v20, bsl_r(v37, bsl_r(v43, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v25 = v46;
					break 'b5;
				}
			} else {
				v25 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v23 = i0c15a2e26e2442c0(cx, fp.wrapping_add(0), v2, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `ch_aggregates_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1baee55d1498946d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v127: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v117: R<1>;
	let mut v119: u32;
	v2 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = (((a0 as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v26 = (((v19.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v31 = (((v19.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v26)) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = (((v19.wrapping_add(((v31.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v37, v38, v39, v40) = (v2, 1u32, splat(if v18 { u32::MAX } else { 0 }), v6);
	'l1: loop {
		'b4: {
			v41 = i059ed994cb3b1818(cx, fp.wrapping_add(3584), v37, v19, v21, a1, v38);
			if ((v41 == 4294967295u32)) {
				v44 = bsl_r(v37, splat(if false { u32::MAX } else { 0 }), v39);
				v45 = orr_r(v40, v37);
				(v49, v50) = (v45, v44);
				break 'b4;
			} else {
				v47 = any(&v37);
				if v47 {
					v54 = v41.wrapping_add(48u32);
					v58 = (((v19.wrapping_add(((v41.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v47 {
						if ((0u32 < v58)) {
							(v61, v62, v63, v64, v65) = (v37, splat(v54 as u32), v39, v40, 0u32);
							'l15: loop {
								'b20: {
									v66 = add_r(v62, splat(4u32 as u32));
									v69 = ld_u32(base_on(&v61, 0u64.wrapping_add((v19 as u64))), ix_on(v61, v66), 1);
									v70 = add_r(v62, splat(12u32 as u32));
									v73 = ld_u32(base_on(&v61, 0u64.wrapping_add((v19 as u64))), ix_on(v61, v70), 1);
									v75 = ceq_r(and_r(v73, splat(255u32 as u32)), splat(255u32 as u32));
									v78 = and_r(v75, ceq_r(and_r(v69, splat(2147483648u32 as u32)), splat(0u32 as u32)));
									v79 = v78;
									v80 = and_r(v61, v79);
									v81 = any(&v80);
									if v81 {
										'b21: {
											v88 = ceq_r(v69, splat(v35 as u32));
											v89 = v88;
											v90 = bic_r(v80, v89);
											v91 = any(&v90);
											if v91 {
												v111 = (words1(v69)[first(&v90) & 7] as u32);
												v112 = i7b798359dfffa64e(cx, fp.wrapping_add(3584), v90, a0, v111, v35, true);
												v113 = bsl_r(v90, v112, v88);
												v116 = v113;
												break 'b21;
											} else {
												v116 = v88;
												break 'b21;
											}
										}
										v117 = bsl_r(v80, v116, v78);
										v94 = v117;
										break 'b20;
									} else {
										v94 = v78;
										break 'b20;
									}
								}
								v95 = v94;
								v96 = and_r(v61, v95);
								v97 = bsl_r(v96, splat(if true { u32::MAX } else { 0 }), v63);
								v98 = orr_r(v64, v96);
								v99 = bic_r(v61, v98);
								v100 = add_r(v62, splat(8u32 as u32));
								v103 = ld_u32(base_on(&v99, 0u64.wrapping_add((v19 as u64))), ix_on(v99, v100), 1);
								v108 = bsl_r(v99, add_r(v62, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v103)))), v62);
								v109 = any(&v99);
								if v109 {
									v119 = v65.wrapping_add(1u32);
									if v109 {
										if ((v119 < v58)) {
											(v61, v62, v63, v64, v65) = (v99, v108, v97, v98, v119);
											continue 'l15;
										} else {
											(v49, v50) = (v98, v97);
											break 'b4;
										}
									} else {
										(v49, v50) = (v98, v97);
										break 'b4;
									}
								} else {
									(v49, v50) = (v98, v97);
									break 'b4;
								}
							}
						} else {
							(v49, v50) = (v40, v39);
							break 'b4;
						}
					} else {
						(v49, v50) = (v40, v39);
						break 'b4;
					}
				} else {
					(v49, v50) = (v40, v39);
					break 'b4;
				}
			}
		}
		v51 = bic_r(v37, v49);
		v52 = any(&v51);
		if v52 {
			v127 = v38.wrapping_add(1u32);
			if v52 {
				(v37, v38, v39, v40) = (v51, v127, v50, v49);
				continue 'l1;
			} else {
				return v50;
			}
		} else {
			return v50;
		}
	}
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bb9e5a4233741ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = i4c1c4ad10a4c9318(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = i4c1c4ad10a4c9318(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

