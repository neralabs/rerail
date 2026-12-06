//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `blk`, called.
pub(super) unsafe fn ie44e1d67537a4b9f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v98: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<4>;
	let mut v111: R<4>;
	let mut v123: bool;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: R<4>;
	let mut v135: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v159: R<4>;
	let mut v148: R<4>;
	let mut v160: bool;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<4>;
	let mut v172: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v185: R<4>;
	let mut v197: bool;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<4>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<4>;
	let mut v209: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v222: R<4>;
	let mut v234: bool;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v245: R<4>;
	let mut v248: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<4>;
	let mut v246: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v259: R<4>;
	let mut v271: bool;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<4>;
	let mut v283: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v304: R<4>;
	let mut v307: R<4>;
	let mut v296: R<4>;
	let mut v308: bool;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<4>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v320: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v344: R<4>;
	let mut v333: R<4>;
	let mut v345: bool;
	let mut v347: R<4>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<4>;
	let mut v359: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<4>;
	let mut v357: R<4>;
	let mut v373: R<4>;
	let mut v374: R<4>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v370: R<4>;
	let mut v382: bool;
	let mut v384: R<4>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<4>;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v394: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v415: R<4>;
	let mut v418: R<4>;
	let mut v407: R<4>;
	let mut v419: bool;
	let mut v421: R<4>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v430: R<4>;
	let mut v433: R<4>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v443: R<4>;
	let mut v431: R<4>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v452: R<4>;
	let mut v455: R<4>;
	let mut v444: R<4>;
	let mut v456: bool;
	let mut v458: R<4>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v480: R<4>;
	let mut v468: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v492: R<4>;
	let mut v481: R<4>;
	let mut v493: bool;
	let mut v495: R<4>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v504: R<4>;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<4>;
	let mut v505: R<4>;
	let mut v521: R<4>;
	let mut v522: R<4>;
	let mut v524: R<2>;
	let mut v526: R<4>;
	let mut v529: R<4>;
	let mut v518: R<4>;
	let mut v530: bool;
	let mut v532: R<4>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v541: R<4>;
	let mut v544: R<4>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v554: R<4>;
	let mut v542: R<4>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v561: R<2>;
	let mut v563: R<4>;
	let mut v566: R<4>;
	let mut v555: R<4>;
	let mut v567: bool;
	let mut v569: R<4>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v578: R<4>;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v591: R<4>;
	let mut v579: R<4>;
	let mut v595: R<4>;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v600: R<4>;
	let mut v603: R<4>;
	let mut v592: R<4>;
	let mut v604: bool;
	let mut v606: R<4>;
	let mut v608: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v615: R<4>;
	let mut v618: R<4>;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v628: R<4>;
	let mut v616: R<4>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v635: R<2>;
	let mut v637: R<4>;
	let mut v640: R<4>;
	let mut v629: R<4>;
	let mut v641: bool;
	let mut v643: R<4>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v652: R<4>;
	let mut v655: R<4>;
	let mut v657: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v665: R<4>;
	let mut v653: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v672: R<2>;
	let mut v674: R<4>;
	let mut v677: R<4>;
	let mut v666: R<4>;
	let mut v678: bool;
	let mut v680: R<4>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v689: R<4>;
	let mut v692: R<4>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v702: R<4>;
	let mut v690: R<4>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v709: R<2>;
	let mut v711: R<4>;
	let mut v714: R<4>;
	let mut v703: R<4>;
	let mut v715: bool;
	let mut v717: R<4>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v726: R<4>;
	let mut v729: R<4>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v739: R<4>;
	let mut v727: R<4>;
	let mut v743: R<4>;
	let mut v744: R<4>;
	let mut v746: R<2>;
	let mut v748: R<4>;
	let mut v751: R<4>;
	let mut v740: R<4>;
	let mut v752: bool;
	let mut v754: R<4>;
	let mut v756: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v763: R<4>;
	let mut v766: R<4>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v776: R<4>;
	let mut v764: R<4>;
	let mut v780: R<4>;
	let mut v781: R<4>;
	let mut v783: R<2>;
	let mut v785: R<4>;
	let mut v788: R<4>;
	let mut v777: R<4>;
	let mut v789: bool;
	let mut v791: R<4>;
	let mut v794: R<4>;
	let mut v795: R<4>;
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
				v55 = iedc19e3fdb171010(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v54, a1);
				v57 = lda_u64_o(add64(v55, splat64(16u64 as u64)), v21);
				v58 = add64(a0, splat64(168u64 as u64));
				v59 = lda_u64(v58, v21);
				v61 = lda_u32_o(add64(v59, splat64(0u64 as u64)), v21);
				v63 = lo::<2, 4>(shr64(v57, (32u64 as u32) % 64));
				v65 = ceq_r(v61, v63);
				v66 = and_r(v21, v65);
				v67 = bic_r(v21, v65);
				v68 = any(&v66);
				if v68 {
					v75 = lda_u64(add64(a0, splat64(8u64 as u64)), v66);
					v76 = lda_u64(v58, v66);
					v78 = lda_u32_o(add64(v76, splat64(4u64 as u64)), v66);
					v80 = sub64(v75, cat_w(v78, R([vdupq_n_u32(0); 2])));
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
									v119 = sub64(v114, cat_w(v117, R([vdupq_n_u32(0); 2])));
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
													v156 = sub64(v151, cat_w(v154, R([vdupq_n_u32(0); 2])));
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
																	v193 = sub64(v188, cat_w(v191, R([vdupq_n_u32(0); 2])));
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
																					v230 = sub64(v225, cat_w(v228, R([vdupq_n_u32(0); 2])));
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
																									v267 = sub64(v262, cat_w(v265, R([vdupq_n_u32(0); 2])));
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
																													v304 = sub64(v299, cat_w(v302, R([vdupq_n_u32(0); 2])));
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
																																	v341 = sub64(v336, cat_w(v339, R([vdupq_n_u32(0); 2])));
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
																																					v378 = sub64(v373, cat_w(v376, R([vdupq_n_u32(0); 2])));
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
																																									v415 = sub64(v410, cat_w(v413, R([vdupq_n_u32(0); 2])));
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
																																													v452 = sub64(v447, cat_w(v450, R([vdupq_n_u32(0); 2])));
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
																																																	v489 = sub64(v484, cat_w(v487, R([vdupq_n_u32(0); 2])));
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
																																																					v526 = sub64(v521, cat_w(v524, R([vdupq_n_u32(0); 2])));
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
																																																									v563 = sub64(v558, cat_w(v561, R([vdupq_n_u32(0); 2])));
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
																																																													v600 = sub64(v595, cat_w(v598, R([vdupq_n_u32(0); 2])));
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
																																																																	v637 = sub64(v632, cat_w(v635, R([vdupq_n_u32(0); 2])));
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
																																																																					v674 = sub64(v669, cat_w(v672, R([vdupq_n_u32(0); 2])));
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
																																																																									v711 = sub64(v706, cat_w(v709, R([vdupq_n_u32(0); 2])));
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
																																																																													v748 = sub64(v743, cat_w(v746, R([vdupq_n_u32(0); 2])));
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
																																																																																	v785 = sub64(v780, cat_w(v783, R([vdupq_n_u32(0); 2])));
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
			v98 = add64(v95, cat_w((lo::<2, 4>(v57)), R([vdupq_n_u32(0); 2])));
			v72 = v98;
			break 'b5;
		} else {
			v70 = iffd78ce768041283(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v21, v48, a1);
			v72 = v70;
			break 'b5;
		}
	}
	return v72;
}

/// `merge_sort_items_n`, called.
pub(super) unsafe fn ie4c2fb36b2035e4f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u32;
	v1 = k;
	v8 = (cx.fp as u64).wrapping_add(7424);
	v9 = (cx.fp as u64).wrapping_add(14080);
	i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v11 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
	core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	v15 = (((v9.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v16 = (cx.fp as u64).wrapping_add(20736);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v18);
	v20 = (cx.fp as u64).wrapping_add(22784);
	i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v19, v15);
	v22 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
	core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
	v25 = (((v17 as u64)) as *const u32).read_unaligned();
	v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v25);
	v27 = ia7cab78970294f36(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v8, v16, a5);
	return v27;
}

/// `wave_retract_header`'s chunk of every lane.
pub(super) unsafe fn ie4d30c05b108de57(cx: Cx) {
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
	i7e522ea16ecbd635(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of_key`, called.
pub(super) unsafe fn ie4d88b1bf1f0e977(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v16: R<4>;
	let mut v35: u64;
	let mut v40: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v43: u32;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v54: R<4>;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v30 = clt_r(splat(v12 as u32), a4);
				v31 = and_r(v11, v30);
				v32 = any(&v31);
				if v32 {
					v35 = (v12 as u64);
					v40 = bsl_w(v31, orr_r(v13, splat64(v35.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v32 {
						v43 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v31, v43, v40);
						continue 'l1;
					} else {
						v16 = v40;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((cx.fp as u64).wrapping_add(6912), 352);
			v18 = (l64(a0)[first(&v1) & 7] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = (l64(a2)[first(&v1) & 7] as u64);
			v24 = eq64(a2, splat64(v22 as u64));
			v25 = bic_r(v1, v24);
			v26 = orr_r(v21, v25);
			v27 = any(&v26);
			if v27 {
				i5602749f0ab1283e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
				v47 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			} else {
				i4401583d82c61e75(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, v18, a1, v22, a3, v16, a4);
				v51 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			}
		}
		v54 = fla((cx.fp as u64).wrapping_add(18432), 352);
		cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `intern_hash`'s chunk of every lane.
pub(super) unsafe fn ie5179736ebcd3c9c(cx: Cx) {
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
	id3ca188cd3703a93(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encsum_items_inner`, called.
pub(super) unsafe fn ie5681df3d41e579b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ie9ec73100035c557(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `consolidate_stats_items`'s chunk of every lane.
pub(super) unsafe fn ie57b619de42d91d9(cx: Cx) {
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
	i2c59a4c50d040b9b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_count_items`'s chunk of every lane.
pub(super) unsafe fn ie58961e5c5e6eff9(cx: Cx) {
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
	ic1ff447f71858982(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_clear_items_n`, called.
pub(super) unsafe fn ie648a3f02155970e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `rr_next`, called.
pub(super) unsafe fn ie6c3b8921af21170(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(32u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = ibafe24f87c2473d5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = ibafe24f87c2473d5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i0435b2b106429e90(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `delta_work`, called.
pub(super) unsafe fn ie6d46a4b828bedfc(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v24: R<2>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `enc_run_start`, called.
pub(super) unsafe fn ie6eba7f480283dc4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v16: i64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: bool;
	let mut v97: R<2>;
	let mut v125: R<2>;
	v1 = k;
	v7 = 0u32;
	v11 = R([vdupq_n_u32(0); 2]);
	v16 = 0i64;
	v18 = lda_u64_o(add64(a0, splat64(240u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1))));
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32_o(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = i91d19e147dcce9d2(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v49, a0, a1, sub_r(v30, splat(1u32 as u32)));
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v7 as u32), v11);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = i91d19e147dcce9d2(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v102, a0, a1, v88);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v125 = add_r(v88, splat(1u32 as u32));
							(v87, v88, v89, v90, v91, v92) = (v120, v125, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

