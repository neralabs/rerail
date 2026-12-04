//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `blk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i724a0b838c21070b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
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
		v48 = (l64(a0)[first(&v21)] as u64);
		v50 = eq64(a0, splat64(v48 as u64));
		v51 = bic_r(v21, v50);
		v52 = any(&v51);
		if v52 {
			'b6: {
				v54 = lda_u64(a0, v21);
				v55 = id018a65996959667(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v54, a1);
				v57 = lda_u64(add64(v55, splat64(16u64 as u64)), v21);
				v58 = add64(a0, splat64(168u64 as u64));
				v59 = lda_u64(v58, v21);
				v61 = lda_u32(add64(v59, splat64(0u64 as u64)), v21);
				v63 = lo::<1, 2>(shr64(v57, (32u64 as u32) % 64));
				v65 = ceq_r(v61, v63);
				v66 = and_r(v21, v65);
				v67 = bic_r(v21, v65);
				v68 = any(&v66);
				if v68 {
					v75 = lda_u64(add64(a0, splat64(8u64 as u64)), v66);
					v76 = lda_u64(v58, v66);
					v78 = lda_u32(add64(v76, splat64(4u64 as u64)), v66);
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
						v88 = lda_u32(add64(v86, splat64(0u64 as u64)), v67);
						v90 = ceq_r(v88, splat(0u32 as u32));
						v91 = bic_r(v67, v90);
						v92 = any(&v91);
						if v92 {
							'b15: {
								v100 = lda_u64(v58, v91);
								v102 = lda_u32(add64(v100, splat64(8u64 as u64)), v91);
								v104 = ceq_r(v102, v63);
								v105 = and_r(v91, v104);
								v106 = bic_r(v91, v104);
								v107 = any(&v105);
								if v107 {
									v114 = lda_u64(add64(a0, splat64(16u64 as u64)), v105);
									v115 = lda_u64(v58, v105);
									v117 = lda_u32(add64(v115, splat64(12u64 as u64)), v105);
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
										v127 = lda_u32(add64(v125, splat64(8u64 as u64)), v106);
										v129 = ceq_r(v127, splat(0u32 as u32));
										v130 = bic_r(v106, v129);
										v131 = any(&v130);
										if v131 {
											'b24: {
												v137 = lda_u64(v58, v130);
												v139 = lda_u32(add64(v137, splat64(16u64 as u64)), v130);
												v141 = ceq_r(v139, v63);
												v142 = and_r(v130, v141);
												v143 = bic_r(v130, v141);
												v144 = any(&v142);
												if v144 {
													v151 = lda_u64(add64(a0, splat64(24u64 as u64)), v142);
													v152 = lda_u64(v58, v142);
													v154 = lda_u32(add64(v152, splat64(20u64 as u64)), v142);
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
														v164 = lda_u32(add64(v162, splat64(16u64 as u64)), v143);
														v166 = ceq_r(v164, splat(0u32 as u32));
														v167 = bic_r(v143, v166);
														v168 = any(&v167);
														if v168 {
															'b33: {
																v174 = lda_u64(v58, v167);
																v176 = lda_u32(add64(v174, splat64(24u64 as u64)), v167);
																v178 = ceq_r(v176, v63);
																v179 = and_r(v167, v178);
																v180 = bic_r(v167, v178);
																v181 = any(&v179);
																if v181 {
																	v188 = lda_u64(add64(a0, splat64(32u64 as u64)), v179);
																	v189 = lda_u64(v58, v179);
																	v191 = lda_u32(add64(v189, splat64(28u64 as u64)), v179);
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
																		v201 = lda_u32(add64(v199, splat64(24u64 as u64)), v180);
																		v203 = ceq_r(v201, splat(0u32 as u32));
																		v204 = bic_r(v180, v203);
																		v205 = any(&v204);
																		if v205 {
																			'b42: {
																				v211 = lda_u64(v58, v204);
																				v213 = lda_u32(add64(v211, splat64(32u64 as u64)), v204);
																				v215 = ceq_r(v213, v63);
																				v216 = and_r(v204, v215);
																				v217 = bic_r(v204, v215);
																				v218 = any(&v216);
																				if v218 {
																					v225 = lda_u64(add64(a0, splat64(40u64 as u64)), v216);
																					v226 = lda_u64(v58, v216);
																					v228 = lda_u32(add64(v226, splat64(36u64 as u64)), v216);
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
																						v238 = lda_u32(add64(v236, splat64(32u64 as u64)), v217);
																						v240 = ceq_r(v238, splat(0u32 as u32));
																						v241 = bic_r(v217, v240);
																						v242 = any(&v241);
																						if v242 {
																							'b51: {
																								v248 = lda_u64(v58, v241);
																								v250 = lda_u32(add64(v248, splat64(40u64 as u64)), v241);
																								v252 = ceq_r(v250, v63);
																								v253 = and_r(v241, v252);
																								v254 = bic_r(v241, v252);
																								v255 = any(&v253);
																								if v255 {
																									v262 = lda_u64(add64(a0, splat64(48u64 as u64)), v253);
																									v263 = lda_u64(v58, v253);
																									v265 = lda_u32(add64(v263, splat64(44u64 as u64)), v253);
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
																										v275 = lda_u32(add64(v273, splat64(40u64 as u64)), v254);
																										v277 = ceq_r(v275, splat(0u32 as u32));
																										v278 = bic_r(v254, v277);
																										v279 = any(&v278);
																										if v279 {
																											'b60: {
																												v285 = lda_u64(v58, v278);
																												v287 = lda_u32(add64(v285, splat64(48u64 as u64)), v278);
																												v289 = ceq_r(v287, v63);
																												v290 = and_r(v278, v289);
																												v291 = bic_r(v278, v289);
																												v292 = any(&v290);
																												if v292 {
																													v299 = lda_u64(add64(a0, splat64(56u64 as u64)), v290);
																													v300 = lda_u64(v58, v290);
																													v302 = lda_u32(add64(v300, splat64(52u64 as u64)), v290);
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
																														v312 = lda_u32(add64(v310, splat64(48u64 as u64)), v291);
																														v314 = ceq_r(v312, splat(0u32 as u32));
																														v315 = bic_r(v291, v314);
																														v316 = any(&v315);
																														if v316 {
																															'b69: {
																																v322 = lda_u64(v58, v315);
																																v324 = lda_u32(add64(v322, splat64(56u64 as u64)), v315);
																																v326 = ceq_r(v324, v63);
																																v327 = and_r(v315, v326);
																																v328 = bic_r(v315, v326);
																																v329 = any(&v327);
																																if v329 {
																																	v336 = lda_u64(add64(a0, splat64(64u64 as u64)), v327);
																																	v337 = lda_u64(v58, v327);
																																	v339 = lda_u32(add64(v337, splat64(60u64 as u64)), v327);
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
																																		v349 = lda_u32(add64(v347, splat64(56u64 as u64)), v328);
																																		v351 = ceq_r(v349, splat(0u32 as u32));
																																		v352 = bic_r(v328, v351);
																																		v353 = any(&v352);
																																		if v353 {
																																			'b78: {
																																				v359 = lda_u64(v58, v352);
																																				v361 = lda_u32(add64(v359, splat64(64u64 as u64)), v352);
																																				v363 = ceq_r(v361, v63);
																																				v364 = and_r(v352, v363);
																																				v365 = bic_r(v352, v363);
																																				v366 = any(&v364);
																																				if v366 {
																																					v373 = lda_u64(add64(a0, splat64(72u64 as u64)), v364);
																																					v374 = lda_u64(v58, v364);
																																					v376 = lda_u32(add64(v374, splat64(68u64 as u64)), v364);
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
																																						v386 = lda_u32(add64(v384, splat64(64u64 as u64)), v365);
																																						v388 = ceq_r(v386, splat(0u32 as u32));
																																						v389 = bic_r(v365, v388);
																																						v390 = any(&v389);
																																						if v390 {
																																							'b87: {
																																								v396 = lda_u64(v58, v389);
																																								v398 = lda_u32(add64(v396, splat64(72u64 as u64)), v389);
																																								v400 = ceq_r(v398, v63);
																																								v401 = and_r(v389, v400);
																																								v402 = bic_r(v389, v400);
																																								v403 = any(&v401);
																																								if v403 {
																																									v410 = lda_u64(add64(a0, splat64(80u64 as u64)), v401);
																																									v411 = lda_u64(v58, v401);
																																									v413 = lda_u32(add64(v411, splat64(76u64 as u64)), v401);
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
																																										v423 = lda_u32(add64(v421, splat64(72u64 as u64)), v402);
																																										v425 = ceq_r(v423, splat(0u32 as u32));
																																										v426 = bic_r(v402, v425);
																																										v427 = any(&v426);
																																										if v427 {
																																											'b96: {
																																												v433 = lda_u64(v58, v426);
																																												v435 = lda_u32(add64(v433, splat64(80u64 as u64)), v426);
																																												v437 = ceq_r(v435, v63);
																																												v438 = and_r(v426, v437);
																																												v439 = bic_r(v426, v437);
																																												v440 = any(&v438);
																																												if v440 {
																																													v447 = lda_u64(add64(a0, splat64(88u64 as u64)), v438);
																																													v448 = lda_u64(v58, v438);
																																													v450 = lda_u32(add64(v448, splat64(84u64 as u64)), v438);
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
																																														v460 = lda_u32(add64(v458, splat64(80u64 as u64)), v439);
																																														v462 = ceq_r(v460, splat(0u32 as u32));
																																														v463 = bic_r(v439, v462);
																																														v464 = any(&v463);
																																														if v464 {
																																															'b105: {
																																																v470 = lda_u64(v58, v463);
																																																v472 = lda_u32(add64(v470, splat64(88u64 as u64)), v463);
																																																v474 = ceq_r(v472, v63);
																																																v475 = and_r(v463, v474);
																																																v476 = bic_r(v463, v474);
																																																v477 = any(&v475);
																																																if v477 {
																																																	v484 = lda_u64(add64(a0, splat64(96u64 as u64)), v475);
																																																	v485 = lda_u64(v58, v475);
																																																	v487 = lda_u32(add64(v485, splat64(92u64 as u64)), v475);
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
																																																		v497 = lda_u32(add64(v495, splat64(88u64 as u64)), v476);
																																																		v499 = ceq_r(v497, splat(0u32 as u32));
																																																		v500 = bic_r(v476, v499);
																																																		v501 = any(&v500);
																																																		if v501 {
																																																			'b114: {
																																																				v507 = lda_u64(v58, v500);
																																																				v509 = lda_u32(add64(v507, splat64(96u64 as u64)), v500);
																																																				v511 = ceq_r(v509, v63);
																																																				v512 = and_r(v500, v511);
																																																				v513 = bic_r(v500, v511);
																																																				v514 = any(&v512);
																																																				if v514 {
																																																					v521 = lda_u64(add64(a0, splat64(104u64 as u64)), v512);
																																																					v522 = lda_u64(v58, v512);
																																																					v524 = lda_u32(add64(v522, splat64(100u64 as u64)), v512);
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
																																																						v534 = lda_u32(add64(v532, splat64(96u64 as u64)), v513);
																																																						v536 = ceq_r(v534, splat(0u32 as u32));
																																																						v537 = bic_r(v513, v536);
																																																						v538 = any(&v537);
																																																						if v538 {
																																																							'b123: {
																																																								v544 = lda_u64(v58, v537);
																																																								v546 = lda_u32(add64(v544, splat64(104u64 as u64)), v537);
																																																								v548 = ceq_r(v546, v63);
																																																								v549 = and_r(v537, v548);
																																																								v550 = bic_r(v537, v548);
																																																								v551 = any(&v549);
																																																								if v551 {
																																																									v558 = lda_u64(add64(a0, splat64(112u64 as u64)), v549);
																																																									v559 = lda_u64(v58, v549);
																																																									v561 = lda_u32(add64(v559, splat64(108u64 as u64)), v549);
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
																																																										v571 = lda_u32(add64(v569, splat64(104u64 as u64)), v550);
																																																										v573 = ceq_r(v571, splat(0u32 as u32));
																																																										v574 = bic_r(v550, v573);
																																																										v575 = any(&v574);
																																																										if v575 {
																																																											'b132: {
																																																												v581 = lda_u64(v58, v574);
																																																												v583 = lda_u32(add64(v581, splat64(112u64 as u64)), v574);
																																																												v585 = ceq_r(v583, v63);
																																																												v586 = and_r(v574, v585);
																																																												v587 = bic_r(v574, v585);
																																																												v588 = any(&v586);
																																																												if v588 {
																																																													v595 = lda_u64(add64(a0, splat64(120u64 as u64)), v586);
																																																													v596 = lda_u64(v58, v586);
																																																													v598 = lda_u32(add64(v596, splat64(116u64 as u64)), v586);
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
																																																														v608 = lda_u32(add64(v606, splat64(112u64 as u64)), v587);
																																																														v610 = ceq_r(v608, splat(0u32 as u32));
																																																														v611 = bic_r(v587, v610);
																																																														v612 = any(&v611);
																																																														if v612 {
																																																															'b141: {
																																																																v618 = lda_u64(v58, v611);
																																																																v620 = lda_u32(add64(v618, splat64(120u64 as u64)), v611);
																																																																v622 = ceq_r(v620, v63);
																																																																v623 = and_r(v611, v622);
																																																																v624 = bic_r(v611, v622);
																																																																v625 = any(&v623);
																																																																if v625 {
																																																																	v632 = lda_u64(add64(a0, splat64(128u64 as u64)), v623);
																																																																	v633 = lda_u64(v58, v623);
																																																																	v635 = lda_u32(add64(v633, splat64(124u64 as u64)), v623);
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
																																																																		v645 = lda_u32(add64(v643, splat64(120u64 as u64)), v624);
																																																																		v647 = ceq_r(v645, splat(0u32 as u32));
																																																																		v648 = bic_r(v624, v647);
																																																																		v649 = any(&v648);
																																																																		if v649 {
																																																																			'b150: {
																																																																				v655 = lda_u64(v58, v648);
																																																																				v657 = lda_u32(add64(v655, splat64(128u64 as u64)), v648);
																																																																				v659 = ceq_r(v657, v63);
																																																																				v660 = and_r(v648, v659);
																																																																				v661 = bic_r(v648, v659);
																																																																				v662 = any(&v660);
																																																																				if v662 {
																																																																					v669 = lda_u64(add64(a0, splat64(136u64 as u64)), v660);
																																																																					v670 = lda_u64(v58, v660);
																																																																					v672 = lda_u32(add64(v670, splat64(132u64 as u64)), v660);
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
																																																																						v682 = lda_u32(add64(v680, splat64(128u64 as u64)), v661);
																																																																						v684 = ceq_r(v682, splat(0u32 as u32));
																																																																						v685 = bic_r(v661, v684);
																																																																						v686 = any(&v685);
																																																																						if v686 {
																																																																							'b159: {
																																																																								v692 = lda_u64(v58, v685);
																																																																								v694 = lda_u32(add64(v692, splat64(136u64 as u64)), v685);
																																																																								v696 = ceq_r(v694, v63);
																																																																								v697 = and_r(v685, v696);
																																																																								v698 = bic_r(v685, v696);
																																																																								v699 = any(&v697);
																																																																								if v699 {
																																																																									v706 = lda_u64(add64(a0, splat64(144u64 as u64)), v697);
																																																																									v707 = lda_u64(v58, v697);
																																																																									v709 = lda_u32(add64(v707, splat64(140u64 as u64)), v697);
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
																																																																										v719 = lda_u32(add64(v717, splat64(136u64 as u64)), v698);
																																																																										v721 = ceq_r(v719, splat(0u32 as u32));
																																																																										v722 = bic_r(v698, v721);
																																																																										v723 = any(&v722);
																																																																										if v723 {
																																																																											'b168: {
																																																																												v729 = lda_u64(v58, v722);
																																																																												v731 = lda_u32(add64(v729, splat64(144u64 as u64)), v722);
																																																																												v733 = ceq_r(v731, v63);
																																																																												v734 = and_r(v722, v733);
																																																																												v735 = bic_r(v722, v733);
																																																																												v736 = any(&v734);
																																																																												if v736 {
																																																																													v743 = lda_u64(add64(a0, splat64(152u64 as u64)), v734);
																																																																													v744 = lda_u64(v58, v734);
																																																																													v746 = lda_u32(add64(v744, splat64(148u64 as u64)), v734);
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
																																																																														v756 = lda_u32(add64(v754, splat64(144u64 as u64)), v735);
																																																																														v758 = ceq_r(v756, splat(0u32 as u32));
																																																																														v759 = bic_r(v735, v758);
																																																																														v760 = any(&v759);
																																																																														if v760 {
																																																																															'b177: {
																																																																																v766 = lda_u64(v58, v759);
																																																																																v768 = lda_u32(add64(v766, splat64(152u64 as u64)), v759);
																																																																																v770 = ceq_r(v768, v63);
																																																																																v771 = and_r(v759, v770);
																																																																																v772 = bic_r(v759, v770);
																																																																																v773 = any(&v771);
																																																																																if v773 {
																																																																																	v780 = lda_u64(add64(a0, splat64(160u64 as u64)), v771);
																																																																																	v781 = lda_u64(v58, v771);
																																																																																	v783 = lda_u32(add64(v781, splat64(156u64 as u64)), v771);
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
			v70 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v21, v48, a1);
			v72 = v70;
			break 'b5;
		}
	}
	return v72;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72744d8e944deeac(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `wv_xfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72a9ce12fc773d6a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v21: bool;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v40: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v21 = false;
		v22 = (l64(a0)[first(&v2)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35, v36, v37, v38, v39) = (v2, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32), splat(if v21 { u32::MAX } else { 0 }), v8, splat(if v21 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v40 = any(&v33);
					if v40 {
						v47 = add64(a0, splat64(176u64 as u64));
						v48 = lda_u64(v47, v33);
						v52 = lda_u32(add64(v48, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v33);
						v53 = bsl_r(v33, v52, v35);
						v55 = clt_r(v34, v53);
						v56 = and_r(v33, v55);
						v57 = any(&v56);
						if v57 {
							'b12: {
								v64 = bsl_r(v56, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v34)))), v36);
								v65 = lda_u64(v47, v56);
								v66 = cat_w(v64, R([vdupq_n_u32(0); 1]));
								v68 = lda_u32(add64(v65, v66), v56);
								v70 = ceq_r(v68, splat(3u32 as u32));
								v71 = and_r(v56, v70);
								v72 = bic_r(v56, v70);
								v73 = any(&v71);
								if v73 {
									v76 = add64(a0, splat64(184u64 as u64));
									v77 = lda_u64(v76, v71);
									v78 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, v77, a2, a3, a4, v34);
									v79 = lda_u64(v76, v71);
									v80 = lda_u64(v47, v71);
									v84 = lda_u32(add64(v80, cat_w(add_r(v64, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
									v87 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, v79, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v89 = ne64(v78, v87);
									v90 = and_r(v71, v89);
									v91 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v37);
									v92 = orr_r(v38, v90);
									(v95, v96) = (v91, v92);
									break 'b12;
								} else {
									(v95, v96) = (v37, v38);
									break 'b12;
								}
							}
							'b17: {
								v97 = any(&v72);
								if v97 {
									'b18: {
										v99 = lda_u64(v47, v72);
										v101 = lda_u32(add64(v99, v66), v72);
										v102 = ceq_r(v101, splat(2u32 as u32));
										v104 = orr_r(v102, ceq_r(v101, splat(4u32 as u32)));
										v107 = bsl_r(v72, orr_r(v104, ceq_r(v101, splat(5u32 as u32))), v39);
										v108 = v107;
										v109 = and_r(v72, v108);
										v110 = any(&v109);
										if v110 {
											v120 = lda_u64(add64(a0, splat64(184u64 as u64)), v109);
											v121 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a0, v120, a2, a3, a4, v34);
											v122 = i83f36e53dcee6859(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a0, v64);
											v124 = bsl_r(v109, ne64(v121, v122), v107);
											v127 = v124;
											break 'b18;
										} else {
											v127 = v107;
											break 'b18;
										}
									}
									v128 = v127;
									v129 = and_r(v72, v128);
									v130 = bsl_r(v129, splat(if false { u32::MAX } else { 0 }), v95);
									v131 = orr_r(v96, v129);
									(v113, v114, v115) = (v131, v130, v107);
									break 'b17;
								} else {
									(v113, v114, v115) = (v96, v95, v39);
									break 'b17;
								}
							}
							v116 = bic_r(v56, v113);
							v117 = any(&v116);
							if v117 {
								v134 = bsl_r(v116, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36, v37, v38, v39) = (v116, v134, v53, v64, v114, v113, v115);
								continue 'l3;
							} else {
								(v42, v43) = (v113, v114);
								break 'b9;
							}
						} else {
							(v42, v43) = (v38, v37);
							break 'b9;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b9;
					}
				}
				v44 = bic_r(v2, v42);
				v45 = bsl_r(v44, splat(if true { u32::MAX } else { 0 }), v43);
				v31 = v45;
				break 'b4;
			}
		} else {
			v29 = i39dfd8b5f3446cf8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v22, a1, a2, a3, a4);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72c178102a3f47e0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v12, a1, a2, true);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v3)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v3);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v3)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v3, v76);
				v78 = (l64(v23)[first(&v3)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v3, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v3);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v3, v99);
			v101 = fla(cx.fp as u64 + 25188, 104);
			v102 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v103 = fla(cx.fp as u64 + 25176, 104);
			v104 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v106 = bsl_r(v100, mul_r(v102, v104), splat(0u32 as u32));
			v29 = v106;
			break 'b5;
		} else {
			v27 = ie080049b13d5c797(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73042aeed035d1d3(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v49: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	'b5: {
		v4 = k;
		v13 = 0u32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a3)[first(&v4)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v30 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v29 as u32));
				v32 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v34 = lda_u32(add64(v30, splat64(352u64 as u64)), v4);
				v35 = cne_r(v34, splat(0u32 as u32));
				v36 = v35;
				v37 = and_r(v4, v36);
				v39 = lda_u32(add64(v30, splat64(356u64 as u64)), v37);
				v41 = and_r(v35, ceq_r(v39, splat(0u32 as u32)));
				v42 = (v32 == 3u32);
				if v42 {
					v51 = splat(if v42 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v49 = (v32 == 4u32);
					if v49 {
						v59 = lda_u32(add64(v30, splat64(364u64 as u64)), v4);
						v60 = cne_r(v59, splat(0u32 as u32));
						v51 = v60;
						break 'b6;
					} else {
						v51 = splat(if v49 { u32::MAX } else { 0 });
						break 'b6;
					}
				}
			}
			'b11: {
				v53 = and_r(v41, v51);
				v54 = and_r(v4, v53);
				v55 = bic_r(v4, v53);
				v56 = any(&v54);
				if v56 {
					v64 = lda_u32(add64(v30, splat64(320u64 as u64)), v54);
					v67 = v64;
					break 'b11;
				} else {
					v67 = splat(v13 as u32);
					break 'b11;
				}
			}
			v68 = bsl_r(v55, splat(0u32 as u32), v67);
			v46 = v68;
			break 'b5;
		} else {
			v44 = id1164ad8e8e2f48e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2, v21, a4, a5);
			v46 = splat(v44 as u32);
			break 'b5;
		}
	}
	return v46;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73590c07ccb19578(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i14f51b6721a5aad0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i1298acd8d93c6114(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ib362a31b1373950c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `src_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73a4d86bbd9e9c5e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v40: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v108: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v77: R<1>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = mul_r(a4, splat(16u32 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v14); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v14);
	v18 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v20 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(a3, v16), v14);
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, v14), a3);
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), a4);
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, a4), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(a2, mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = iab38e8faf8b5fbf1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, a0, v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v108 = bsl_r(v44, add_r(v34, a4), v34);
						(v33, v34, v35, v36, v37) = (v44, v108, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73faa1e89bcb643c(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v28: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b3: {
		v1 = k;
		v14 = false;
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v20 = fla(cx.fp as u64 + 8704, 352);
			v21 = fla(cx.fp as u64 + 19968, 352);
			ia60bf708d1b15692(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v16, 0u32, a1, 1u32, a2);
			v23 = fla(cx.fp as u64 + 62464, 352);
			cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 62464), &v1, 352);
			cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 19968), &v1, 352);
			v26 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v20);
			(v30, v31, v32, v33, v34, v35) = (v1, v26, splat(if v14 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v36 = any(&v30);
				if v36 {
					v39 = cne_r(v31, splat(4294967295u32 as u32));
					v40 = and_r(v30, v39);
					v41 = any(&v40);
					if v41 {
						'b11: {
							v44 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v40, a0, v16, v31, 2u32);
							v45 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v40, a0, v16, v31, 3u32);
							v46 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
							v47 = v46;
							v48 = and_r(v40, v47);
							v49 = any(&v48);
							if v49 {
								v52 = lt64s(a4, v44);
								v53 = eq64(a4, v44);
								v57 = bsl_r(v48, orr_r(v52, and_r(v53, lt64s(a5, v45))), v32);
								v59 = bsl_r(v48, ceq_r(v57, R([vdupq_n_u32(0); 1])), v46);
								(v62, v63) = (v59, v57);
								break 'b11;
							} else {
								(v62, v63) = (v46, v32);
								break 'b11;
							}
						}
						'b16: {
							v64 = v62;
							v65 = and_r(v40, v64);
							v66 = bic_r(v40, v65);
							v67 = any(&v66);
							if v67 {
								'b17: {
									v69 = ceq_r(v33, splat(4294967295u32 as u32));
									v70 = v69;
									v71 = bic_r(v66, v70);
									v72 = any(&v71);
									if v72 {
										v79 = lt64s(v44, v34);
										v80 = eq64(v44, v34);
										v84 = bsl_r(v71, orr_r(v79, and_r(v80, lt64s(v45, v35))), v69);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v69;
										break 'b17;
									}
								}
								v88 = v87;
								v89 = and_r(v66, v88);
								v90 = bsl_r(v89, v31, v33);
								v91 = bsl_w(v89, v44, v34);
								v92 = bsl_w(v89, v45, v35);
								(v75, v76, v77) = (v90, v91, v92);
								break 'b16;
							} else {
								(v75, v76, v77) = (v33, v34, v35);
								break 'b16;
							}
						}
						if v41 {
							v94 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v40, v20);
							v95 = bsl_r(v40, v94, v31);
							(v30, v31, v32, v33, v34, v35) = (v40, v95, v63, v75, v76, v77);
							continue 'l4;
						} else {
							v28 = v75;
							break 'b3;
						}
					} else {
						v28 = v33;
						break 'b3;
					}
				} else {
					v28 = v33;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i740a5ebfa90918d6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v113: R<2>;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v223: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v180: R<1>;
	v7 = k;
	v28 = (l64(a0)[first(&v7)] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v7, v30);
	v32 = (l64(a1)[first(&v7)] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v7, v34);
	v36 = orr_r(v31, v35);
	v37 = (l64(a2)[first(&v7)] as u64);
	v39 = eq64(a2, splat64(v37 as u64));
	v40 = bic_r(v7, v39);
	v41 = orr_r(v36, v40);
	v42 = any(&v41);
	if v42 {
		v44 = fla(cx.fp as u64 + 3584, 472);
		cpy(at((cx.fp as u64 + 3584), iota(0), 472), l64(a2), &v7, 472);
		v46 = fla(cx.fp as u64 + 3804, 472);
		v47 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v48 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v47); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v49 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v50 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v49); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v51 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 472);
		v53 = cge_r(v48, v51);
		v54 = and_r(v7, v53);
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			'b9: {
				v60 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v55, a0, v44, v48);
				v61 = lda_u64(a1, v55);
				v66 = lda_u32(add64(v61, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v55);
				v67 = fla(cx.fp as u64 + 3588, 472);
				v68 = ld_u32(((cx.fp as u64 + 3588)) as *const u8, iota(0), 472);
				v70 = cge_r(v48, v68);
				v71 = and_r(v55, v70);
				v72 = any(&v71);
				if v72 {
					'b10: {
						v75 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
						v76 = bsl_r(v71, { let w0 = words1(v66); let w1 = words1(v75); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v77 = add_r(v60, splat(40u32 as u32));
						v80 = cat_w(and_r(v77, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v83 = lda_u32(add64(a0, cat_w(v77, R([vdupq_n_u32(0); 1]))), v71);
						v87 = lo::<1, 2>(add64(v80, mul64(sx64(v83), splat64((4i64 as i64) as u64))));
						v91 = add64(a0, cat_w(add_r(v87, mul_r(splat(4u32 as u32), v50)), R([vdupq_n_u32(0); 1])));
						v92 = fla(cx.fp as u64 + 3808, 472);
						v93 = ld_u32(((cx.fp as u64 + 3808)) as *const u8, iota(0), 472);
						sta_u32(v91, v71, add_r(v93, v76));
						v96 = add_r(v60, splat(72u32 as u32));
						v100 = lda_u32(add64(a0, cat_w(add_r(v96, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
						v102 = cne_r(v100, splat(0u32 as u32));
						v103 = and_r(v71, v102);
						v104 = any(&v103);
						if v104 {
							v113 = cat_w(and_r(v96, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
							v116 = lda_u32(add64(a0, cat_w(v96, R([vdupq_n_u32(0); 1]))), v103);
							v122 = add64(a0, cat_w((lo::<1, 2>(add64(v113, mul64(sx64(v116), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
							v124 = add64(v122, cat_w(v50, R([vdupq_n_u32(0); 1])));
							v125 = add64(v44, splat64(232u64 as u64));
							v126 = add64(v44, splat64(56u64 as u64));
							v127 = cat_w(v48, R([vdupq_n_u32(0); 1]));
							v129 = add64(v126, mul64(v127, splat64(32u64 as u64)));
							v130 = add64(v44, splat64(16u64 as u64));
							v133 = lda_u32(add64(v130, mul64(v127, splat64(4u64 as u64))), v103);
							v134 = i074797daad7db20c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v103, v125, v76, v129, v133);
							sta_u8(v124, v103, and_r(v134, splat(0xff)));
							break 'b10;
						} else {
							break 'b10;
						}
					}
					'b17: {
						v139 = add_r(v60, splat(56u32 as u32));
						v143 = lda_u32(add64(a0, cat_w(add_r(v139, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
						v144 = cne_r(v143, splat(0u32 as u32));
						v145 = v144;
						v146 = and_r(v71, v145);
						v150 = and_r(v144, ceq_r(and_r(v50, splat(63)), splat(0u32 as u32)));
						v151 = and_r(v71, v150);
						v152 = any(&v151);
						if v152 {
							v156 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
							v159 = lda_u32(add64(a0, cat_w(v139, R([vdupq_n_u32(0); 1]))), v151);
							v163 = lo::<1, 2>(add64(v156, mul64(sx64(v159), splat64((8i64 as i64) as u64))));
							v168 = add64(a0, cat_w(add_r(v163, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1])));
							v169 = add64(v44, splat64(232u64 as u64));
							v170 = add64(v44, splat64(56u64 as u64));
							v175 = lda_u32(add64(add64(v170, mul64(cat_w(v48, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), splat64(0u64 as u64)), v151);
							v176 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v151, v169, v76, v175);
							sta_u64(v168, v151, v176);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v180 = orr_r(v54, v71);
					v107 = v180;
					break 'b9;
				} else {
					v107 = v54;
					break 'b9;
				}
			}
			v108 = bic_r(v55, v107);
			v109 = any(&v108);
			if v109 {
				v182 = fla(cx.fp as u64 + 21248, 472);
				cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 3584), &v108, 472);
				v184 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, a0, v182, v48);
				v188 = lda_u32(add64(a0, cat_w(add_r(v184, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
				v190 = cne_r(v188, splat(0u32 as u32));
				v191 = and_r(v108, v190);
				v192 = orr_r(v107, v191);
				v193 = bic_r(v108, v192);
				v194 = any(&v193);
				if v194 {
					v197 = add_r(v60, splat(40u32 as u32));
					v198 = (!3u32);
					v200 = cat_w(and_r(v197, splat(v198 as u32)), R([vdupq_n_u32(0); 1]));
					v203 = lda_u32(add64(a0, cat_w(v197, R([vdupq_n_u32(0); 1]))), v193);
					v207 = lo::<1, 2>(add64(v200, mul64(sx64(v203), splat64((4i64 as i64) as u64))));
					v208 = mul_r(splat(4u32 as u32), v50);
					v211 = add64(a0, cat_w(add_r(v207, v208), R([vdupq_n_u32(0); 1])));
					v212 = fla(cx.fp as u64 + 3808, 472);
					v213 = ld_u32(((cx.fp as u64 + 3808)) as *const u8, iota(0), 472);
					v214 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
					sta_u32(v211, v193, add_r(v213, bsl_r(v193, { let w0 = words1(v66); let w1 = words1(v214); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
					v218 = add_r(v60, splat(48u32 as u32));
					v220 = cat_w(and_r(v218, splat(v198 as u32)), R([vdupq_n_u32(0); 1]));
					v223 = lda_u32(add64(a0, cat_w(v218, R([vdupq_n_u32(0); 1]))), v193);
					v230 = add64(a0, cat_w(add_r((lo::<1, 2>(add64(v220, mul64(sx64(v223), splat64((4i64 as i64) as u64))))), v208), R([vdupq_n_u32(0); 1])));
					v231 = lda_u64(a1, v193);
					v233 = lda_u32(add64(a1, splat64(20u64 as u64)), v193);
					v238 = lda_u64(add64(v231, cat_w(add_r(v233, mul_r(splat(8u32 as u32), v66)), R([vdupq_n_u32(0); 1]))), v193);
					v240 = lo::<1, 2>(shr64(v238, (32u64 as u32) % 64));
					sta_u32(v230, v193, and_r(v240, splat(((!1u32)) as u32)));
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
		ia07fb124acf7871f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v28, v32, v37, a3, a4);
		return ;
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74514150c6f001b0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v188: u32;
	let mut v189: R<1>;
	let mut v200: R<1>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v236: R<1>;
	let mut v240: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v259: u32;
	v24 = k;
	v29 = 0u32;
	v49 = (l64(a0)[first(&v24)] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24)] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							(v235, v236) = (0u32, splat(v29 as u32));
							'l33: loop {
								v240 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v245 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								v246 = bsl_r(v112, v245, v236);
								sta_u32(v240, v112, v246);
								if v157 {
									v259 = v235.wrapping_add(1u32);
									if v157 {
										if ((v259 < 8u32)) {
											(v235, v236) = (v259, v246);
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v249 = add64(a2, splat64(96u64 as u64));
					v251 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v249, v112, v251);
					v254 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v255 = bsl_r(v112, v254, v156);
					v179 = v255;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 1])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v269 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v272 = v269;
					break 'b30;
				} else {
					v272 = splat(v29 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v272));
			return ;
		}
	} else {
		ib5d791ec309f318e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v49, a1, v53);
		return ;
	}
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75494ba3e5e6248f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i36baedfdd19ee0a9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

