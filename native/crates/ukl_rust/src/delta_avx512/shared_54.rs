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
pub(super) unsafe fn ib39937a8f77e561c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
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
		v48 = (l64(a0)[first(&v21) & 15] as u64);
		v50 = eq64(a0, splat64(v48 as u64));
		v51 = bic_r(v21, v50);
		v52 = any(&v51);
		if v52 {
			'b6: {
				v54 = lda_u64(a0, v21);
				v55 = ibac287bf207d4039(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v54, a1);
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

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3b342454cef72dd(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v38: bool;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: bool;
	let mut v47: bool;
	let mut v111: bool;
	let mut v44: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v60: bool;
	let mut v114: bool;
	let mut v117: bool;
	let mut v103: u32;
	let mut v61: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v63: bool;
	let mut v87: u32;
	let mut v90: u64;
	let mut v94: u32;
	let mut v96: bool;
	let mut v64: bool;
	let mut v65: u64;
	let mut v66: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v100: u32;
	let mut v128: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v167: u32;
	let mut v159: u32;
	let mut v172: u32;
	let mut v215: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u64;
	let mut v191: u32;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v227: u32;
	let mut v207: u32;
	let mut v221: u32;
	let mut v222: bool;
	let mut v261: u32;
	let mut v238: u32;
	let mut v239: bool;
	let mut v242: bool;
	let mut v264: u64;
	let mut v246: u32;
	let mut v247: u32;
	let mut v251: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(6912);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, false);
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						v47 = any(&v4);
						if v47 {
							v49 = v21.wrapping_add(56u64);
							v50 = (((v21 as u64)) as *const u32).read_unaligned();
							v54 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v29, v49.wrapping_add((((v50 as u64)).wrapping_mul(32u64))));
							v55 = (v54 == v24);
							(v58, v59, v60) = (v4, 0u32, v55);
							'l16: loop {
								'b28: {
									v61 = any(&v58);
									if v61 {
										v82 = splat(if ((((v59 < v54)) & v60)) { u32::MAX } else { 0 });
										v83 = and_r(v58, v82);
										v84 = any(&v83);
										if v84 {
											v87 = (((v21 as u64)) as *const u32).read_unaligned();
											v90 = v49.wrapping_add((((v87 as u64)).wrapping_mul(32u64)));
											v94 = (((v90.wrapping_add((((v59 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v96 = if any(&v83) { ((v94 == v59)) } else { v60 };
											if v84 {
												v100 = if any(&v83) { v59.wrapping_add(1u32) } else { v59 };
												(v58, v59, v60) = (v83, v100, v96);
												continue 'l16;
											} else {
												v63 = v96;
												break 'b28;
											}
										} else {
											v63 = v60;
											break 'b28;
										}
									} else {
										v63 = v60;
										break 'b28;
									}
								}
								v64 = (v30 | v63);
								v65 = v21.wrapping_add(36u64);
								v66 = (((v21 as u64)) as *const u32).read_unaligned();
								(((v65.wrapping_add((((v66 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
								v71 = v21.wrapping_add(16u64);
								v72 = (((v21 as u64)) as *const u32).read_unaligned();
								(((v21 as u64)) as *mut u32).write_unaligned(v72.wrapping_add(1u32));
								(((v71.wrapping_add((((v72 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v54);
								v43 = v64;
								break 'b9;
							}
						} else {
							v43 = v30;
							break 'b9;
						}
					}
				}
				v44 = any(&v4);
				if v44 {
					v103 = v29.wrapping_add(1u32);
					if v44 {
						if ((v103 < v26)) {
							(v29, v30) = (v103, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = false;
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b17: {
			v111 = (v24 <= 8u32);
			if v111 {
				v114 = (!v38);
				v117 = v114;
				break 'b17;
			} else {
				v117 = v111;
				break 'b17;
			}
		}
		'b31: {
			v118 = splat(if v117 { u32::MAX } else { 0 });
			v119 = and_r(v4, v118);
			v120 = any(&v119);
			if v120 {
				'b36: {
					if v120 {
						if ((0u32 < v24)) {
							v128 = 0u32;
							'l39: loop {
								v129 = v21.wrapping_add(56u64);
								v130 = (((v21 as u64)) as *const u32).read_unaligned();
								v133 = v129.wrapping_add((((v130 as u64)).wrapping_mul(32u64)));
								(((v133.wrapping_add((((v128 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v128);
								if v120 {
									v159 = v128.wrapping_add(1u32);
									if v120 {
										if ((v159 < v24)) {
											v128 = v159;
											continue 'l39;
										} else {
											break 'b36;
										}
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							}
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				}
				v139 = v21.wrapping_add(36u64);
				v140 = (((v21 as u64)) as *const u32).read_unaligned();
				(((v139.wrapping_add((((v140 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
				v145 = v21.wrapping_add(16u64);
				v146 = (((v21 as u64)) as *const u32).read_unaligned();
				(((v21 as u64)) as *mut u32).write_unaligned(v146.wrapping_add(1u32));
				(((v145.wrapping_add((((v146 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v24);
				break 'b31;
			} else {
				break 'b31;
			}
		}
		'b42: {
			v124 = (cx.fp as u64).wrapping_add(6916);
			v125 = (((v21 as u64)) as *const u32).read_unaligned();
			(((v124 as u64)) as *mut u32).write_unaligned(v125);
			if v39 {
				if v27 {
					v167 = 0u32;
					'l45: loop {
						'b56: {
							v172 = (((v20.wrapping_add(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v172 & 1u32)) == 0u32)) {
								break 'b56;
							} else {
								if v39 {
									v184 = v21.wrapping_add(36u64);
									v185 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v184.wrapping_add((((v185 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v172);
									v190 = v21.wrapping_add(16u64);
									v191 = (((v21 as u64)) as *const u32).read_unaligned();
									v194 = v190.wrapping_add((((v191 as u64)).wrapping_mul(4u64)));
									v195 = v21.wrapping_add(56u64);
									v196 = (((v21 as u64)) as *const u32).read_unaligned();
									v200 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v167, v195.wrapping_add((((v196 as u64)).wrapping_mul(32u64))));
									(((v194 as u64)) as *mut u32).write_unaligned(v200);
									v202 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v21 as u64)) as *mut u32).write_unaligned(v202.wrapping_add(1u32));
									break 'b56;
								} else {
									break 'b56;
								}
							}
						}
						if v39 {
							v207 = v167.wrapping_add(1u32);
							if v39 {
								if ((v207 < v26)) {
									v167 = v207;
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v39 {
			'b61: {
				v215 = (cx.fp as u64).wrapping_add(6924);
				(((v215 as u64)) as *mut u32).write_unaligned(0u32);
				if v39 {
					if v27 {
						v219 = 0u32;
						'l64: loop {
							'b74: {
								v221 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v222 = (v221 != 0u32);
								if v222 {
									v238 = (((v20.wrapping_add(((64u32.wrapping_add(v219.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v239 = (v238 == 32u32);
									v242 = v239;
									break 'b74;
								} else {
									v242 = v222;
									break 'b74;
								}
							}
							'b77: {
								if v242 {
									v246 = 1u32;
									break 'b77;
								} else {
									v246 = 0u32;
									break 'b77;
								}
							}
							v247 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v215 as u64)) as *mut u32).write_unaligned(v247.wrapping_add(v246));
							if v39 {
								v251 = v219.wrapping_add(1u32);
								if v39 {
									if ((v251 < v26)) {
										v219 = v251;
										continue 'l64;
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							} else {
								break 'b61;
							}
						}
					} else {
						break 'b61;
					}
				} else {
					break 'b61;
				}
			}
			'b71: {
				v224 = (cx.fp as u64).wrapping_add(6920);
				v225 = (((v215 as u64)) as *const u32).read_unaligned();
				v227 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v227 == 3u32)) {
					v261 = v24;
					break 'b71;
				} else {
					v261 = 0u32;
					break 'b71;
				}
			}
			(((v224 as u64)) as *mut u32).write_unaligned(v225.wrapping_add(v261));
			v264 = (cx.fp as u64).wrapping_add(15872);
			core::ptr::copy((v21 as u64) as *const u8, (v264 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib44fa8e5a2495565(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i430383db25abb6b4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib454d36f2058a9a1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v3 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, true);
		v12 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(26112), 64);
		cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v30 = ld_u64(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 64);
		v32 = lda_u32(add64(v30, splat64(8u64 as u64)), v3);
		v34 = cne_r(v32, splat(0u32 as u32));
		v35 = bic_r(v3, v34);
		v36 = any(&v35);
		if v36 {
			v38 = fla((cx.fp as u64).wrapping_add(26112), 216);
			cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(7424), &v35, 216);
			v40 = fla((cx.fp as u64).wrapping_add(26296), 216);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(26296)) as *const u8, iota(0), 216);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v35);
			v44 = bsl_r(v35, v43, splat(0u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4c0891a3560ce07(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v44: R<1>;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v90: u64;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v131: R<1>;
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: u64;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v204: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v274: u64;
	let mut v275: i64;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: i64;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: u64;
	let mut v285: i64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: i64;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v311: u64;
	let mut v312: u64;
	let mut v313: u32;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v319: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v321: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v268: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v362: i64;
	let mut v363: i64;
	let mut v364: R<2>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v36 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
	(v38, v39, v40, v41) = (v3, splat(v36 as u32), v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = a0.wrapping_add(224u64);
						v57 = (((v56 as u64)) as *const u64).read_unaligned();
						v58 = a0.wrapping_add(232u64);
						v59 = (((v58 as u64)) as *const u32).read_unaligned();
						v62 = 420u32.wrapping_add(4u32.wrapping_mul(v59.wrapping_add(1u32)));
						v63 = (((v56 as u64)) as *const u64).read_unaligned();
						v64 = (((v58 as u64)) as *const u32).read_unaligned();
						v69 = (((v63.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = v62.wrapping_add(36u32.wrapping_mul(v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v76 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32))));
						v79 = ld_u32((0u64.wrapping_add((v57 as u64))) as *const u8, ix_on(v52, v76), 1);
						v81 = (((a0.wrapping_add(240u64) as u64)) as *const u32).read_unaligned();
						v83 = cne_r(v79, splat(v81 as u32));
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = (((v56 as u64)) as *const u64).read_unaligned();
							v91 = (((v58 as u64)) as *const u32).read_unaligned();
							v94 = 420u32.wrapping_add(4u32.wrapping_mul(v91.wrapping_add(1u32)));
							v95 = (((v56 as u64)) as *const u64).read_unaligned();
							v96 = (((v58 as u64)) as *const u32).read_unaligned();
							v101 = (((v95.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v96)) as u64))) as u64)) as *const u32).read_unaligned();
							v103 = v94.wrapping_add(36u32.wrapping_mul(v101));
							v106 = add_r(splat(v103 as u32), mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32))));
							v109 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v86, v106), 1);
							v110 = i1f3f63d2cb7437c0(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i4500a8633ed0711a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v113, a0, v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						v131 = bsl_r(v119, v72, v39);
						(v38, v39, v40, v41) = (v119, v131, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v134 = (words1(v44)[first(&v47) & 15] as u32);
				v135 = ic0e11f00caa5df6d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v47, a0, v134, 26u32);
				v136 = (words1(v135)[first(&v47) & 15] as u32);
				v137 = bsl_r(v47, splat(v136 as u32), splat(4294967295u32 as u32));
				v140 = v137;
				break 'b14;
			} else {
				v140 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v142 = ceq_r(v140, splat(4294967295u32 as u32));
			v143 = and_r(v3, v142);
			v144 = any(&v143);
			if v144 {
				(((a3 as u64)) as *mut u32).write_unaligned(a2);
				(v149, v150) = (v143, 14u32);
				break 'b19;
			} else {
				(v149, v150) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v151 = bic_r(v3, v149);
			v152 = any(&v151);
			if v152 {
				v154 = (cx.fp as u64).wrapping_add(1536);
				v155 = ie10593086cf1a390(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v151, a0, v140, v154, a3);
				v157 = cne_r(v155, splat(4294967295u32 as u32));
				v158 = and_r(v151, v157);
				v159 = bsl_r(v158, v155, splat(v150 as u32));
				v160 = orr_r(v149, v158);
				v161 = bic_r(v151, v160);
				v162 = any(&v161);
				if v162 {
					v167 = a0.wrapping_add(8u64);
					v168 = (((v167 as u64)) as *const u64).read_unaligned();
					v169 = a0.wrapping_add(32u64);
					v170 = (((v167 as u64)) as *const u64).read_unaligned();
					v171 = i6cb4bb4085b319c8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v161, v168, v169, v170, a2);
					(v174, v175, v176, v177, v178, v179, v180) = (v161, splat(v171 as u32), v160, v159, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v181 = any(&v174);
							if v181 {
								v192 = cne_r(v175, splat(4294967295u32 as u32));
								v193 = and_r(v174, v192);
								v194 = any(&v193);
								if v194 {
									'b35: {
										v197 = ia9d7543333ffe25b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v193, a0, v175);
										v198 = ceq_r(v197, R([vdupq_n_u32(0); 1]));
										v199 = v198;
										v200 = bic_r(v193, v199);
										v201 = any(&v200);
										if v201 {
											v204 = i4500a8633ed0711a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v200, a0, v175);
											v209 = bsl_r(v200, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v204, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v198);
											v212 = v209;
											break 'b35;
										} else {
											v212 = v198;
											break 'b35;
										}
									}
									'b43: {
										v213 = v212;
										v214 = and_r(v193, v213);
										v215 = bic_r(v193, v214);
										v216 = bic_r(v215, v176);
										v217 = any(&v216);
										if v217 {
											'b46: {
												v219 = i4500a8633ed0711a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v216, a0, v175);
												v222 = cne_r(and_r(v219, splat(65535u32 as u32)), splat(41u32 as u32));
												v223 = and_r(v216, v222);
												v224 = any(&v223);
												if v224 {
													(((a3 as u64)) as *mut u32).write_unaligned(a2);
													v236 = bsl_r(v223, splat(15u32 as u32), v177);
													v237 = orr_r(v176, v223);
													(v240, v241) = (v237, v236);
													break 'b46;
												} else {
													(v240, v241) = (v176, v177);
													break 'b46;
												}
											}
											v242 = bic_r(v216, v214);
											v243 = bic_r(v242, v240);
											v244 = any(&v243);
											if v244 {
												'b59: {
													v247 = ceq_r(v178, splat(0u32 as u32));
													v248 = and_r(v243, v247);
													v249 = any(&v248);
													if v249 {
														v252 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v248, a0, v175);
														v253 = bsl_w(v248, v252, v179);
														v256 = v253;
														break 'b59;
													} else {
														v256 = v179;
														break 'b59;
													}
												}
												'b65: {
													v258 = ceq_r(v178, splat(1u32 as u32));
													v259 = and_r(v243, v258);
													v260 = any(&v259);
													if v260 {
														v262 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v259, a0, v175);
														v263 = bsl_w(v259, v262, v180);
														v266 = v263;
														break 'b65;
													} else {
														v266 = v180;
														break 'b65;
													}
												}
												v268 = bsl_r(v243, add_r(v178, splat(1u32 as u32)), v178);
												(v227, v228, v229, v230, v231) = (v240, v241, v268, v256, v266);
												break 'b43;
											} else {
												(v227, v228, v229, v230, v231) = (v240, v241, v178, v179, v180);
												break 'b43;
											}
										} else {
											(v227, v228, v229, v230, v231) = (v176, v177, v178, v179, v180);
											break 'b43;
										}
									}
									v232 = bic_r(v193, v227);
									v233 = any(&v232);
									if v233 {
										v270 = i34b940e67a8794ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v232, a0, a2, v175);
										v271 = bsl_r(v232, v270, v175);
										(v174, v175, v176, v177, v178, v179, v180) = (v232, v271, v227, v228, v229, v230, v231);
										continue 'l25;
									} else {
										(v183, v184, v185, v186, v187) = (v227, v231, v229, v228, v230);
										break 'b30;
									}
								} else {
									(v183, v184, v185, v186, v187) = (v176, v180, v178, v177, v179);
									break 'b30;
								}
							} else {
								(v183, v184, v185, v186, v187) = (v176, v180, v178, v177, v179);
								break 'b30;
							}
						}
						v188 = bic_r(v161, v183);
						v189 = any(&v188);
						if v189 {
							'b40: {
								v274 = a0.wrapping_add(208u64);
								v275 = (((v274 as u64)) as *const i64).read_unaligned();
								v276 = eq64(v184, splat64(v275 as u64));
								v277 = v276;
								v278 = and_r(v188, v277);
								v279 = (((base_on(&v278, (v274 as u64)) as u64)) as *const i64).read_unaligned();
								v281 = and_r(v276, splat(if ((v279 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v283 = and_r(v281, ceq_r(v185, splat(3u32 as u32)));
								v284 = a0.wrapping_add(216u64);
								v285 = (((v284 as u64)) as *const i64).read_unaligned();
								v286 = eq64(v184, splat64(v285 as u64));
								v287 = v286;
								v288 = and_r(v188, v287);
								v289 = (((base_on(&v288, (v284 as u64)) as u64)) as *const i64).read_unaligned();
								v291 = and_r(v286, splat(if ((v289 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v292 = clt_r(v185, splat(3u32 as u32));
								v296 = orr_r(v292, ceq_r(orr_r(v283, v291), R([vdupq_n_u32(0); 1])));
								v297 = and_r(v188, v296);
								v298 = any(&v297);
								if v298 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v302 = bsl_r(v297, splat(15u32 as u32), v186);
									v303 = orr_r(v183, v297);
									(v306, v307) = (v303, v302);
									break 'b40;
								} else {
									(v306, v307) = (v183, v186);
									break 'b40;
								}
							}
							v308 = bic_r(v188, v306);
							v309 = any(&v308);
							if v309 {
								v311 = (((v167 as u64)) as *const u64).read_unaligned();
								v312 = (((v167 as u64)) as *const u64).read_unaligned();
								v313 = i6cb4bb4085b319c8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v308, v311, v169, v312, a2);
								(v316, v317, v318) = (v308, splat(v313 as u32), splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v319 = any(&v316);
										if v319 {
											v324 = cne_r(v317, splat(4294967295u32 as u32));
											v325 = and_r(v316, v324);
											v326 = any(&v325);
											if v326 {
												'b64: {
													v329 = ia9d7543333ffe25b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v325, a0, v317);
													v330 = ceq_r(v329, R([vdupq_n_u32(0); 1]));
													v331 = v330;
													v332 = bic_r(v325, v331);
													v333 = any(&v332);
													if v333 {
														v336 = i4500a8633ed0711a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v332, a0, v317);
														v341 = bsl_r(v332, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v336, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v330);
														v344 = v341;
														break 'b64;
													} else {
														v344 = v330;
														break 'b64;
													}
												}
												'b70: {
													v345 = v344;
													v346 = and_r(v325, v345);
													v347 = bic_r(v325, v346);
													v348 = bic_r(v347, v306);
													v349 = any(&v348);
													if v349 {
														'b71: {
															v352 = cge_r(v318, splat(2u32 as u32));
															v353 = and_r(v348, v352);
															v354 = any(&v353);
															if v354 {
																v362 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
																v363 = (((v154 as u64)) as *const i64).read_unaligned();
																v364 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v353, a0, v317);
																i1bd4e8fce911cd63(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v353, a1, 8u32, splat64(v362 as u64), splat64(v363 as u64), v187, v184, v364, splat64(((a2 as i64)) as u64));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v370 = bsl_r(v348, add_r(v318, splat(1u32 as u32)), v318);
														v357 = v370;
														break 'b70;
													} else {
														v357 = v318;
														break 'b70;
													}
												}
												v358 = bic_r(v325, v306);
												v359 = any(&v358);
												if v359 {
													v372 = i34b940e67a8794ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v358, a0, a2, v317);
													v373 = bsl_r(v358, v372, v317);
													(v316, v317, v318) = (v358, v373, v357);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v321 = bsl_r(v308, splat(4294967295u32 as u32), v307);
									v165 = v321;
									break 'b24;
								}
							} else {
								v165 = v307;
								break 'b24;
							}
						} else {
							v165 = v186;
							break 'b24;
						}
					}
				} else {
					v165 = v159;
					break 'b24;
				}
			} else {
				v165 = splat(v150 as u32);
				break 'b24;
			}
		}
		return v165;
	}
}

/// `merge_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4d528e63075f78e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v170: u32;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v187: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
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
									cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 16], &v115, 176);
									v148 = fla((cx.fp as u64).wrapping_add(27904), 216);
									v149 = fla((cx.fp as u64).wrapping_add(34816), 216);
									i2997757f3ac0b186(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, false);
									v151 = fla((cx.fp as u64).wrapping_add(66560), 216);
									cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(66560), &v115, 216);
									cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(34816), &v115, 216);
									v154 = fla((cx.fp as u64).wrapping_add(41728), 64);
									v155 = v142.wrapping_add(4u64);
									v156 = (((v155 as u64)) as *const u32).read_unaligned();
									v157 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v156 as u32));
									v158 = fla((cx.fp as u64).wrapping_add(28116), 216);
									v159 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
									v160 = fla((cx.fp as u64).wrapping_add(43776), 64);
									v161 = (l64(v157)[first(&v115) & 15] as u64);
									v163 = eq64(v157, splat64(v161 as u64));
									v164 = bic_r(v115, v163);
									v165 = any(&v164);
									if v165 {
										iac65ed64d893059b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v157, v159);
										v174 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									} else {
										i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v161, v159);
										v178 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v182 = (((v155 as u64)) as *const u32).read_unaligned();
								v183 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v182 as u32));
								v184 = fla((cx.fp as u64).wrapping_add(41740), 64);
								v185 = ld_u32(((cx.fp as u64).wrapping_add(41740)) as *const u8, iota(0), 64);
								v168 = v185;
								break 'b27;
							} else {
								v168 = splat(v44 as u32);
								break 'b27;
							}
						}
						v170 = (words1(bsl_r(v137, splat(0u32 as u32), v168))[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v170);
						if v62 {
							v187 = v85.wrapping_add(1u32);
							if v62 {
								if ((v187 < v47)) {
									v85 = v187;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_change_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib509146391515c42(cx: Cx) {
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
	i9b660c9f5381342f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib515e511c21fad45(cx: Cx) {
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
	i2bd1609cb220870f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib51be9bb061642d8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = ie558fc8ab1a0ec42(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = ie558fc8ab1a0ec42(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

