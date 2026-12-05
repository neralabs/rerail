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
pub(super) unsafe fn ic59ec7a5fd4ec438(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v101: R<2>;
	let mut v113: bool;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v125: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v138: R<2>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v162: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v175: R<2>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v199: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v212: R<2>;
	let mut v224: bool;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v236: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v249: R<2>;
	let mut v261: bool;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v273: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<1>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v286: R<2>;
	let mut v298: bool;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v310: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v323: R<2>;
	let mut v335: bool;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<2>;
	let mut v347: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v360: R<2>;
	let mut v372: bool;
	let mut v374: R<2>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v396: R<2>;
	let mut v384: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v397: R<2>;
	let mut v409: bool;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v433: R<2>;
	let mut v421: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v434: R<2>;
	let mut v446: bool;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v470: R<2>;
	let mut v458: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<1>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v471: R<2>;
	let mut v483: bool;
	let mut v485: R<2>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v495: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<1>;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v508: R<2>;
	let mut v520: bool;
	let mut v522: R<2>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v534: R<2>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v544: R<2>;
	let mut v532: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v545: R<2>;
	let mut v557: bool;
	let mut v559: R<2>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v581: R<2>;
	let mut v569: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v588: R<1>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v582: R<2>;
	let mut v594: bool;
	let mut v596: R<2>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v618: R<2>;
	let mut v606: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: R<1>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v619: R<2>;
	let mut v631: bool;
	let mut v633: R<2>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v642: R<2>;
	let mut v645: R<2>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v655: R<2>;
	let mut v643: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v662: R<1>;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v656: R<2>;
	let mut v668: bool;
	let mut v670: R<2>;
	let mut v672: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v679: R<2>;
	let mut v682: R<2>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v692: R<2>;
	let mut v680: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v699: R<1>;
	let mut v701: R<2>;
	let mut v704: R<2>;
	let mut v693: R<2>;
	let mut v705: bool;
	let mut v707: R<2>;
	let mut v709: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v716: R<2>;
	let mut v719: R<2>;
	let mut v721: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v729: R<2>;
	let mut v717: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v736: R<1>;
	let mut v738: R<2>;
	let mut v741: R<2>;
	let mut v730: R<2>;
	let mut v742: bool;
	let mut v744: R<2>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v753: R<2>;
	let mut v756: R<2>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v766: R<2>;
	let mut v754: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v773: R<1>;
	let mut v775: R<2>;
	let mut v778: R<2>;
	let mut v767: R<2>;
	let mut v779: bool;
	let mut v781: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = lda_u64(a0, v21);
		v49 = ibac287bf207d4039(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, a1);
		v51 = lda_u64(add64(v49, splat64(16u64 as u64)), v21);
		v52 = add64(a0, splat64(168u64 as u64));
		v53 = lda_u64(v52, v21);
		v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v21);
		v57 = lo::<1, 2>(shr64(v51, (32u64 as u32) % 64));
		v59 = ceq_r(v55, v57);
		v60 = and_r(v21, v59);
		v61 = bic_r(v21, v59);
		v62 = any(&v60);
		if v62 {
			v65 = lda_u64(add64(a0, splat64(8u64 as u64)), v60);
			v66 = lda_u64(v52, v60);
			v68 = lda_u32(add64(v66, splat64(4u64 as u64)), v60);
			v70 = sub64(v65, cat_w(v68, R([vdupq_n_u32(0); 1])));
			v73 = v70;
			break 'b3;
		} else {
			v73 = splat64(v29 as u64);
			break 'b3;
		}
	}
	'b8: {
		v74 = any(&v61);
		if v74 {
			'b11: {
				v76 = lda_u64(v52, v61);
				v78 = lda_u32(add64(v76, splat64(0u64 as u64)), v61);
				v80 = ceq_r(v78, splat(0u32 as u32));
				v81 = bic_r(v61, v80);
				v82 = any(&v81);
				if v82 {
					'b12: {
						v90 = lda_u64(v52, v81);
						v92 = lda_u32(add64(v90, splat64(8u64 as u64)), v81);
						v94 = ceq_r(v92, v57);
						v95 = and_r(v81, v94);
						v96 = bic_r(v81, v94);
						v97 = any(&v95);
						if v97 {
							v104 = lda_u64(add64(a0, splat64(16u64 as u64)), v95);
							v105 = lda_u64(v52, v95);
							v107 = lda_u32(add64(v105, splat64(12u64 as u64)), v95);
							v109 = sub64(v104, cat_w(v107, R([vdupq_n_u32(0); 1])));
							v112 = v109;
							break 'b12;
						} else {
							v112 = splat64(v29 as u64);
							break 'b12;
						}
					}
					'b17: {
						v113 = any(&v96);
						if v113 {
							'b20: {
								v115 = lda_u64(v52, v96);
								v117 = lda_u32(add64(v115, splat64(8u64 as u64)), v96);
								v119 = ceq_r(v117, splat(0u32 as u32));
								v120 = bic_r(v96, v119);
								v121 = any(&v120);
								if v121 {
									'b21: {
										v127 = lda_u64(v52, v120);
										v129 = lda_u32(add64(v127, splat64(16u64 as u64)), v120);
										v131 = ceq_r(v129, v57);
										v132 = and_r(v120, v131);
										v133 = bic_r(v120, v131);
										v134 = any(&v132);
										if v134 {
											v141 = lda_u64(add64(a0, splat64(24u64 as u64)), v132);
											v142 = lda_u64(v52, v132);
											v144 = lda_u32(add64(v142, splat64(20u64 as u64)), v132);
											v146 = sub64(v141, cat_w(v144, R([vdupq_n_u32(0); 1])));
											v149 = v146;
											break 'b21;
										} else {
											v149 = splat64(v29 as u64);
											break 'b21;
										}
									}
									'b26: {
										v150 = any(&v133);
										if v150 {
											'b29: {
												v152 = lda_u64(v52, v133);
												v154 = lda_u32(add64(v152, splat64(16u64 as u64)), v133);
												v156 = ceq_r(v154, splat(0u32 as u32));
												v157 = bic_r(v133, v156);
												v158 = any(&v157);
												if v158 {
													'b30: {
														v164 = lda_u64(v52, v157);
														v166 = lda_u32(add64(v164, splat64(24u64 as u64)), v157);
														v168 = ceq_r(v166, v57);
														v169 = and_r(v157, v168);
														v170 = bic_r(v157, v168);
														v171 = any(&v169);
														if v171 {
															v178 = lda_u64(add64(a0, splat64(32u64 as u64)), v169);
															v179 = lda_u64(v52, v169);
															v181 = lda_u32(add64(v179, splat64(28u64 as u64)), v169);
															v183 = sub64(v178, cat_w(v181, R([vdupq_n_u32(0); 1])));
															v186 = v183;
															break 'b30;
														} else {
															v186 = splat64(v29 as u64);
															break 'b30;
														}
													}
													'b35: {
														v187 = any(&v170);
														if v187 {
															'b38: {
																v189 = lda_u64(v52, v170);
																v191 = lda_u32(add64(v189, splat64(24u64 as u64)), v170);
																v193 = ceq_r(v191, splat(0u32 as u32));
																v194 = bic_r(v170, v193);
																v195 = any(&v194);
																if v195 {
																	'b39: {
																		v201 = lda_u64(v52, v194);
																		v203 = lda_u32(add64(v201, splat64(32u64 as u64)), v194);
																		v205 = ceq_r(v203, v57);
																		v206 = and_r(v194, v205);
																		v207 = bic_r(v194, v205);
																		v208 = any(&v206);
																		if v208 {
																			v215 = lda_u64(add64(a0, splat64(40u64 as u64)), v206);
																			v216 = lda_u64(v52, v206);
																			v218 = lda_u32(add64(v216, splat64(36u64 as u64)), v206);
																			v220 = sub64(v215, cat_w(v218, R([vdupq_n_u32(0); 1])));
																			v223 = v220;
																			break 'b39;
																		} else {
																			v223 = splat64(v29 as u64);
																			break 'b39;
																		}
																	}
																	'b44: {
																		v224 = any(&v207);
																		if v224 {
																			'b47: {
																				v226 = lda_u64(v52, v207);
																				v228 = lda_u32(add64(v226, splat64(32u64 as u64)), v207);
																				v230 = ceq_r(v228, splat(0u32 as u32));
																				v231 = bic_r(v207, v230);
																				v232 = any(&v231);
																				if v232 {
																					'b48: {
																						v238 = lda_u64(v52, v231);
																						v240 = lda_u32(add64(v238, splat64(40u64 as u64)), v231);
																						v242 = ceq_r(v240, v57);
																						v243 = and_r(v231, v242);
																						v244 = bic_r(v231, v242);
																						v245 = any(&v243);
																						if v245 {
																							v252 = lda_u64(add64(a0, splat64(48u64 as u64)), v243);
																							v253 = lda_u64(v52, v243);
																							v255 = lda_u32(add64(v253, splat64(44u64 as u64)), v243);
																							v257 = sub64(v252, cat_w(v255, R([vdupq_n_u32(0); 1])));
																							v260 = v257;
																							break 'b48;
																						} else {
																							v260 = splat64(v29 as u64);
																							break 'b48;
																						}
																					}
																					'b53: {
																						v261 = any(&v244);
																						if v261 {
																							'b56: {
																								v263 = lda_u64(v52, v244);
																								v265 = lda_u32(add64(v263, splat64(40u64 as u64)), v244);
																								v267 = ceq_r(v265, splat(0u32 as u32));
																								v268 = bic_r(v244, v267);
																								v269 = any(&v268);
																								if v269 {
																									'b57: {
																										v275 = lda_u64(v52, v268);
																										v277 = lda_u32(add64(v275, splat64(48u64 as u64)), v268);
																										v279 = ceq_r(v277, v57);
																										v280 = and_r(v268, v279);
																										v281 = bic_r(v268, v279);
																										v282 = any(&v280);
																										if v282 {
																											v289 = lda_u64(add64(a0, splat64(56u64 as u64)), v280);
																											v290 = lda_u64(v52, v280);
																											v292 = lda_u32(add64(v290, splat64(52u64 as u64)), v280);
																											v294 = sub64(v289, cat_w(v292, R([vdupq_n_u32(0); 1])));
																											v297 = v294;
																											break 'b57;
																										} else {
																											v297 = splat64(v29 as u64);
																											break 'b57;
																										}
																									}
																									'b62: {
																										v298 = any(&v281);
																										if v298 {
																											'b65: {
																												v300 = lda_u64(v52, v281);
																												v302 = lda_u32(add64(v300, splat64(48u64 as u64)), v281);
																												v304 = ceq_r(v302, splat(0u32 as u32));
																												v305 = bic_r(v281, v304);
																												v306 = any(&v305);
																												if v306 {
																													'b66: {
																														v312 = lda_u64(v52, v305);
																														v314 = lda_u32(add64(v312, splat64(56u64 as u64)), v305);
																														v316 = ceq_r(v314, v57);
																														v317 = and_r(v305, v316);
																														v318 = bic_r(v305, v316);
																														v319 = any(&v317);
																														if v319 {
																															v326 = lda_u64(add64(a0, splat64(64u64 as u64)), v317);
																															v327 = lda_u64(v52, v317);
																															v329 = lda_u32(add64(v327, splat64(60u64 as u64)), v317);
																															v331 = sub64(v326, cat_w(v329, R([vdupq_n_u32(0); 1])));
																															v334 = v331;
																															break 'b66;
																														} else {
																															v334 = splat64(v29 as u64);
																															break 'b66;
																														}
																													}
																													'b71: {
																														v335 = any(&v318);
																														if v335 {
																															'b74: {
																																v337 = lda_u64(v52, v318);
																																v339 = lda_u32(add64(v337, splat64(56u64 as u64)), v318);
																																v341 = ceq_r(v339, splat(0u32 as u32));
																																v342 = bic_r(v318, v341);
																																v343 = any(&v342);
																																if v343 {
																																	'b75: {
																																		v349 = lda_u64(v52, v342);
																																		v351 = lda_u32(add64(v349, splat64(64u64 as u64)), v342);
																																		v353 = ceq_r(v351, v57);
																																		v354 = and_r(v342, v353);
																																		v355 = bic_r(v342, v353);
																																		v356 = any(&v354);
																																		if v356 {
																																			v363 = lda_u64(add64(a0, splat64(72u64 as u64)), v354);
																																			v364 = lda_u64(v52, v354);
																																			v366 = lda_u32(add64(v364, splat64(68u64 as u64)), v354);
																																			v368 = sub64(v363, cat_w(v366, R([vdupq_n_u32(0); 1])));
																																			v371 = v368;
																																			break 'b75;
																																		} else {
																																			v371 = splat64(v29 as u64);
																																			break 'b75;
																																		}
																																	}
																																	'b80: {
																																		v372 = any(&v355);
																																		if v372 {
																																			'b83: {
																																				v374 = lda_u64(v52, v355);
																																				v376 = lda_u32(add64(v374, splat64(64u64 as u64)), v355);
																																				v378 = ceq_r(v376, splat(0u32 as u32));
																																				v379 = bic_r(v355, v378);
																																				v380 = any(&v379);
																																				if v380 {
																																					'b84: {
																																						v386 = lda_u64(v52, v379);
																																						v388 = lda_u32(add64(v386, splat64(72u64 as u64)), v379);
																																						v390 = ceq_r(v388, v57);
																																						v391 = and_r(v379, v390);
																																						v392 = bic_r(v379, v390);
																																						v393 = any(&v391);
																																						if v393 {
																																							v400 = lda_u64(add64(a0, splat64(80u64 as u64)), v391);
																																							v401 = lda_u64(v52, v391);
																																							v403 = lda_u32(add64(v401, splat64(76u64 as u64)), v391);
																																							v405 = sub64(v400, cat_w(v403, R([vdupq_n_u32(0); 1])));
																																							v408 = v405;
																																							break 'b84;
																																						} else {
																																							v408 = splat64(v29 as u64);
																																							break 'b84;
																																						}
																																					}
																																					'b89: {
																																						v409 = any(&v392);
																																						if v409 {
																																							'b92: {
																																								v411 = lda_u64(v52, v392);
																																								v413 = lda_u32(add64(v411, splat64(72u64 as u64)), v392);
																																								v415 = ceq_r(v413, splat(0u32 as u32));
																																								v416 = bic_r(v392, v415);
																																								v417 = any(&v416);
																																								if v417 {
																																									'b93: {
																																										v423 = lda_u64(v52, v416);
																																										v425 = lda_u32(add64(v423, splat64(80u64 as u64)), v416);
																																										v427 = ceq_r(v425, v57);
																																										v428 = and_r(v416, v427);
																																										v429 = bic_r(v416, v427);
																																										v430 = any(&v428);
																																										if v430 {
																																											v437 = lda_u64(add64(a0, splat64(88u64 as u64)), v428);
																																											v438 = lda_u64(v52, v428);
																																											v440 = lda_u32(add64(v438, splat64(84u64 as u64)), v428);
																																											v442 = sub64(v437, cat_w(v440, R([vdupq_n_u32(0); 1])));
																																											v445 = v442;
																																											break 'b93;
																																										} else {
																																											v445 = splat64(v29 as u64);
																																											break 'b93;
																																										}
																																									}
																																									'b98: {
																																										v446 = any(&v429);
																																										if v446 {
																																											'b101: {
																																												v448 = lda_u64(v52, v429);
																																												v450 = lda_u32(add64(v448, splat64(80u64 as u64)), v429);
																																												v452 = ceq_r(v450, splat(0u32 as u32));
																																												v453 = bic_r(v429, v452);
																																												v454 = any(&v453);
																																												if v454 {
																																													'b102: {
																																														v460 = lda_u64(v52, v453);
																																														v462 = lda_u32(add64(v460, splat64(88u64 as u64)), v453);
																																														v464 = ceq_r(v462, v57);
																																														v465 = and_r(v453, v464);
																																														v466 = bic_r(v453, v464);
																																														v467 = any(&v465);
																																														if v467 {
																																															v474 = lda_u64(add64(a0, splat64(96u64 as u64)), v465);
																																															v475 = lda_u64(v52, v465);
																																															v477 = lda_u32(add64(v475, splat64(92u64 as u64)), v465);
																																															v479 = sub64(v474, cat_w(v477, R([vdupq_n_u32(0); 1])));
																																															v482 = v479;
																																															break 'b102;
																																														} else {
																																															v482 = splat64(v29 as u64);
																																															break 'b102;
																																														}
																																													}
																																													'b107: {
																																														v483 = any(&v466);
																																														if v483 {
																																															'b110: {
																																																v485 = lda_u64(v52, v466);
																																																v487 = lda_u32(add64(v485, splat64(88u64 as u64)), v466);
																																																v489 = ceq_r(v487, splat(0u32 as u32));
																																																v490 = bic_r(v466, v489);
																																																v491 = any(&v490);
																																																if v491 {
																																																	'b111: {
																																																		v497 = lda_u64(v52, v490);
																																																		v499 = lda_u32(add64(v497, splat64(96u64 as u64)), v490);
																																																		v501 = ceq_r(v499, v57);
																																																		v502 = and_r(v490, v501);
																																																		v503 = bic_r(v490, v501);
																																																		v504 = any(&v502);
																																																		if v504 {
																																																			v511 = lda_u64(add64(a0, splat64(104u64 as u64)), v502);
																																																			v512 = lda_u64(v52, v502);
																																																			v514 = lda_u32(add64(v512, splat64(100u64 as u64)), v502);
																																																			v516 = sub64(v511, cat_w(v514, R([vdupq_n_u32(0); 1])));
																																																			v519 = v516;
																																																			break 'b111;
																																																		} else {
																																																			v519 = splat64(v29 as u64);
																																																			break 'b111;
																																																		}
																																																	}
																																																	'b116: {
																																																		v520 = any(&v503);
																																																		if v520 {
																																																			'b119: {
																																																				v522 = lda_u64(v52, v503);
																																																				v524 = lda_u32(add64(v522, splat64(96u64 as u64)), v503);
																																																				v526 = ceq_r(v524, splat(0u32 as u32));
																																																				v527 = bic_r(v503, v526);
																																																				v528 = any(&v527);
																																																				if v528 {
																																																					'b120: {
																																																						v534 = lda_u64(v52, v527);
																																																						v536 = lda_u32(add64(v534, splat64(104u64 as u64)), v527);
																																																						v538 = ceq_r(v536, v57);
																																																						v539 = and_r(v527, v538);
																																																						v540 = bic_r(v527, v538);
																																																						v541 = any(&v539);
																																																						if v541 {
																																																							v548 = lda_u64(add64(a0, splat64(112u64 as u64)), v539);
																																																							v549 = lda_u64(v52, v539);
																																																							v551 = lda_u32(add64(v549, splat64(108u64 as u64)), v539);
																																																							v553 = sub64(v548, cat_w(v551, R([vdupq_n_u32(0); 1])));
																																																							v556 = v553;
																																																							break 'b120;
																																																						} else {
																																																							v556 = splat64(v29 as u64);
																																																							break 'b120;
																																																						}
																																																					}
																																																					'b125: {
																																																						v557 = any(&v540);
																																																						if v557 {
																																																							'b128: {
																																																								v559 = lda_u64(v52, v540);
																																																								v561 = lda_u32(add64(v559, splat64(104u64 as u64)), v540);
																																																								v563 = ceq_r(v561, splat(0u32 as u32));
																																																								v564 = bic_r(v540, v563);
																																																								v565 = any(&v564);
																																																								if v565 {
																																																									'b129: {
																																																										v571 = lda_u64(v52, v564);
																																																										v573 = lda_u32(add64(v571, splat64(112u64 as u64)), v564);
																																																										v575 = ceq_r(v573, v57);
																																																										v576 = and_r(v564, v575);
																																																										v577 = bic_r(v564, v575);
																																																										v578 = any(&v576);
																																																										if v578 {
																																																											v585 = lda_u64(add64(a0, splat64(120u64 as u64)), v576);
																																																											v586 = lda_u64(v52, v576);
																																																											v588 = lda_u32(add64(v586, splat64(116u64 as u64)), v576);
																																																											v590 = sub64(v585, cat_w(v588, R([vdupq_n_u32(0); 1])));
																																																											v593 = v590;
																																																											break 'b129;
																																																										} else {
																																																											v593 = splat64(v29 as u64);
																																																											break 'b129;
																																																										}
																																																									}
																																																									'b134: {
																																																										v594 = any(&v577);
																																																										if v594 {
																																																											'b137: {
																																																												v596 = lda_u64(v52, v577);
																																																												v598 = lda_u32(add64(v596, splat64(112u64 as u64)), v577);
																																																												v600 = ceq_r(v598, splat(0u32 as u32));
																																																												v601 = bic_r(v577, v600);
																																																												v602 = any(&v601);
																																																												if v602 {
																																																													'b138: {
																																																														v608 = lda_u64(v52, v601);
																																																														v610 = lda_u32(add64(v608, splat64(120u64 as u64)), v601);
																																																														v612 = ceq_r(v610, v57);
																																																														v613 = and_r(v601, v612);
																																																														v614 = bic_r(v601, v612);
																																																														v615 = any(&v613);
																																																														if v615 {
																																																															v622 = lda_u64(add64(a0, splat64(128u64 as u64)), v613);
																																																															v623 = lda_u64(v52, v613);
																																																															v625 = lda_u32(add64(v623, splat64(124u64 as u64)), v613);
																																																															v627 = sub64(v622, cat_w(v625, R([vdupq_n_u32(0); 1])));
																																																															v630 = v627;
																																																															break 'b138;
																																																														} else {
																																																															v630 = splat64(v29 as u64);
																																																															break 'b138;
																																																														}
																																																													}
																																																													'b143: {
																																																														v631 = any(&v614);
																																																														if v631 {
																																																															'b146: {
																																																																v633 = lda_u64(v52, v614);
																																																																v635 = lda_u32(add64(v633, splat64(120u64 as u64)), v614);
																																																																v637 = ceq_r(v635, splat(0u32 as u32));
																																																																v638 = bic_r(v614, v637);
																																																																v639 = any(&v638);
																																																																if v639 {
																																																																	'b147: {
																																																																		v645 = lda_u64(v52, v638);
																																																																		v647 = lda_u32(add64(v645, splat64(128u64 as u64)), v638);
																																																																		v649 = ceq_r(v647, v57);
																																																																		v650 = and_r(v638, v649);
																																																																		v651 = bic_r(v638, v649);
																																																																		v652 = any(&v650);
																																																																		if v652 {
																																																																			v659 = lda_u64(add64(a0, splat64(136u64 as u64)), v650);
																																																																			v660 = lda_u64(v52, v650);
																																																																			v662 = lda_u32(add64(v660, splat64(132u64 as u64)), v650);
																																																																			v664 = sub64(v659, cat_w(v662, R([vdupq_n_u32(0); 1])));
																																																																			v667 = v664;
																																																																			break 'b147;
																																																																		} else {
																																																																			v667 = splat64(v29 as u64);
																																																																			break 'b147;
																																																																		}
																																																																	}
																																																																	'b152: {
																																																																		v668 = any(&v651);
																																																																		if v668 {
																																																																			'b155: {
																																																																				v670 = lda_u64(v52, v651);
																																																																				v672 = lda_u32(add64(v670, splat64(128u64 as u64)), v651);
																																																																				v674 = ceq_r(v672, splat(0u32 as u32));
																																																																				v675 = bic_r(v651, v674);
																																																																				v676 = any(&v675);
																																																																				if v676 {
																																																																					'b156: {
																																																																						v682 = lda_u64(v52, v675);
																																																																						v684 = lda_u32(add64(v682, splat64(136u64 as u64)), v675);
																																																																						v686 = ceq_r(v684, v57);
																																																																						v687 = and_r(v675, v686);
																																																																						v688 = bic_r(v675, v686);
																																																																						v689 = any(&v687);
																																																																						if v689 {
																																																																							v696 = lda_u64(add64(a0, splat64(144u64 as u64)), v687);
																																																																							v697 = lda_u64(v52, v687);
																																																																							v699 = lda_u32(add64(v697, splat64(140u64 as u64)), v687);
																																																																							v701 = sub64(v696, cat_w(v699, R([vdupq_n_u32(0); 1])));
																																																																							v704 = v701;
																																																																							break 'b156;
																																																																						} else {
																																																																							v704 = splat64(v29 as u64);
																																																																							break 'b156;
																																																																						}
																																																																					}
																																																																					'b161: {
																																																																						v705 = any(&v688);
																																																																						if v705 {
																																																																							'b164: {
																																																																								v707 = lda_u64(v52, v688);
																																																																								v709 = lda_u32(add64(v707, splat64(136u64 as u64)), v688);
																																																																								v711 = ceq_r(v709, splat(0u32 as u32));
																																																																								v712 = bic_r(v688, v711);
																																																																								v713 = any(&v712);
																																																																								if v713 {
																																																																									'b165: {
																																																																										v719 = lda_u64(v52, v712);
																																																																										v721 = lda_u32(add64(v719, splat64(144u64 as u64)), v712);
																																																																										v723 = ceq_r(v721, v57);
																																																																										v724 = and_r(v712, v723);
																																																																										v725 = bic_r(v712, v723);
																																																																										v726 = any(&v724);
																																																																										if v726 {
																																																																											v733 = lda_u64(add64(a0, splat64(152u64 as u64)), v724);
																																																																											v734 = lda_u64(v52, v724);
																																																																											v736 = lda_u32(add64(v734, splat64(148u64 as u64)), v724);
																																																																											v738 = sub64(v733, cat_w(v736, R([vdupq_n_u32(0); 1])));
																																																																											v741 = v738;
																																																																											break 'b165;
																																																																										} else {
																																																																											v741 = splat64(v29 as u64);
																																																																											break 'b165;
																																																																										}
																																																																									}
																																																																									'b170: {
																																																																										v742 = any(&v725);
																																																																										if v742 {
																																																																											'b173: {
																																																																												v744 = lda_u64(v52, v725);
																																																																												v746 = lda_u32(add64(v744, splat64(144u64 as u64)), v725);
																																																																												v748 = ceq_r(v746, splat(0u32 as u32));
																																																																												v749 = bic_r(v725, v748);
																																																																												v750 = any(&v749);
																																																																												if v750 {
																																																																													'b174: {
																																																																														v756 = lda_u64(v52, v749);
																																																																														v758 = lda_u32(add64(v756, splat64(152u64 as u64)), v749);
																																																																														v760 = ceq_r(v758, v57);
																																																																														v761 = and_r(v749, v760);
																																																																														v762 = bic_r(v749, v760);
																																																																														v763 = any(&v761);
																																																																														if v763 {
																																																																															v770 = lda_u64(add64(a0, splat64(160u64 as u64)), v761);
																																																																															v771 = lda_u64(v52, v761);
																																																																															v773 = lda_u32(add64(v771, splat64(156u64 as u64)), v761);
																																																																															v775 = sub64(v770, cat_w(v773, R([vdupq_n_u32(0); 1])));
																																																																															v778 = v775;
																																																																															break 'b174;
																																																																														} else {
																																																																															v778 = splat64(v29 as u64);
																																																																															break 'b174;
																																																																														}
																																																																													}
																																																																													'b177: {
																																																																														v779 = any(&v762);
																																																																														if v779 {
																																																																															v781 = bsl_w(v762, splat64(0u64 as u64), v778);
																																																																															v784 = v781;
																																																																															break 'b177;
																																																																														} else {
																																																																															v784 = v778;
																																																																															break 'b177;
																																																																														}
																																																																													}
																																																																													v785 = bsl_w(v749, v784, splat64(0u64 as u64));
																																																																													v766 = v785;
																																																																													break 'b173;
																																																																												} else {
																																																																													v766 = splat64(0u64 as u64);
																																																																													break 'b173;
																																																																												}
																																																																											}
																																																																											v767 = bsl_w(v725, v766, v741);
																																																																											v753 = v767;
																																																																											break 'b170;
																																																																										} else {
																																																																											v753 = v741;
																																																																											break 'b170;
																																																																										}
																																																																									}
																																																																									v754 = bsl_w(v712, v753, splat64(0u64 as u64));
																																																																									v729 = v754;
																																																																									break 'b164;
																																																																								} else {
																																																																									v729 = splat64(0u64 as u64);
																																																																									break 'b164;
																																																																								}
																																																																							}
																																																																							v730 = bsl_w(v688, v729, v704);
																																																																							v716 = v730;
																																																																							break 'b161;
																																																																						} else {
																																																																							v716 = v704;
																																																																							break 'b161;
																																																																						}
																																																																					}
																																																																					v717 = bsl_w(v675, v716, splat64(0u64 as u64));
																																																																					v692 = v717;
																																																																					break 'b155;
																																																																				} else {
																																																																					v692 = splat64(0u64 as u64);
																																																																					break 'b155;
																																																																				}
																																																																			}
																																																																			v693 = bsl_w(v651, v692, v667);
																																																																			v679 = v693;
																																																																			break 'b152;
																																																																		} else {
																																																																			v679 = v667;
																																																																			break 'b152;
																																																																		}
																																																																	}
																																																																	v680 = bsl_w(v638, v679, splat64(0u64 as u64));
																																																																	v655 = v680;
																																																																	break 'b146;
																																																																} else {
																																																																	v655 = splat64(0u64 as u64);
																																																																	break 'b146;
																																																																}
																																																															}
																																																															v656 = bsl_w(v614, v655, v630);
																																																															v642 = v656;
																																																															break 'b143;
																																																														} else {
																																																															v642 = v630;
																																																															break 'b143;
																																																														}
																																																													}
																																																													v643 = bsl_w(v601, v642, splat64(0u64 as u64));
																																																													v618 = v643;
																																																													break 'b137;
																																																												} else {
																																																													v618 = splat64(0u64 as u64);
																																																													break 'b137;
																																																												}
																																																											}
																																																											v619 = bsl_w(v577, v618, v593);
																																																											v605 = v619;
																																																											break 'b134;
																																																										} else {
																																																											v605 = v593;
																																																											break 'b134;
																																																										}
																																																									}
																																																									v606 = bsl_w(v564, v605, splat64(0u64 as u64));
																																																									v581 = v606;
																																																									break 'b128;
																																																								} else {
																																																									v581 = splat64(0u64 as u64);
																																																									break 'b128;
																																																								}
																																																							}
																																																							v582 = bsl_w(v540, v581, v556);
																																																							v568 = v582;
																																																							break 'b125;
																																																						} else {
																																																							v568 = v556;
																																																							break 'b125;
																																																						}
																																																					}
																																																					v569 = bsl_w(v527, v568, splat64(0u64 as u64));
																																																					v544 = v569;
																																																					break 'b119;
																																																				} else {
																																																					v544 = splat64(0u64 as u64);
																																																					break 'b119;
																																																				}
																																																			}
																																																			v545 = bsl_w(v503, v544, v519);
																																																			v531 = v545;
																																																			break 'b116;
																																																		} else {
																																																			v531 = v519;
																																																			break 'b116;
																																																		}
																																																	}
																																																	v532 = bsl_w(v490, v531, splat64(0u64 as u64));
																																																	v507 = v532;
																																																	break 'b110;
																																																} else {
																																																	v507 = splat64(0u64 as u64);
																																																	break 'b110;
																																																}
																																															}
																																															v508 = bsl_w(v466, v507, v482);
																																															v494 = v508;
																																															break 'b107;
																																														} else {
																																															v494 = v482;
																																															break 'b107;
																																														}
																																													}
																																													v495 = bsl_w(v453, v494, splat64(0u64 as u64));
																																													v470 = v495;
																																													break 'b101;
																																												} else {
																																													v470 = splat64(0u64 as u64);
																																													break 'b101;
																																												}
																																											}
																																											v471 = bsl_w(v429, v470, v445);
																																											v457 = v471;
																																											break 'b98;
																																										} else {
																																											v457 = v445;
																																											break 'b98;
																																										}
																																									}
																																									v458 = bsl_w(v416, v457, splat64(0u64 as u64));
																																									v433 = v458;
																																									break 'b92;
																																								} else {
																																									v433 = splat64(0u64 as u64);
																																									break 'b92;
																																								}
																																							}
																																							v434 = bsl_w(v392, v433, v408);
																																							v420 = v434;
																																							break 'b89;
																																						} else {
																																							v420 = v408;
																																							break 'b89;
																																						}
																																					}
																																					v421 = bsl_w(v379, v420, splat64(0u64 as u64));
																																					v396 = v421;
																																					break 'b83;
																																				} else {
																																					v396 = splat64(0u64 as u64);
																																					break 'b83;
																																				}
																																			}
																																			v397 = bsl_w(v355, v396, v371);
																																			v383 = v397;
																																			break 'b80;
																																		} else {
																																			v383 = v371;
																																			break 'b80;
																																		}
																																	}
																																	v384 = bsl_w(v342, v383, splat64(0u64 as u64));
																																	v359 = v384;
																																	break 'b74;
																																} else {
																																	v359 = splat64(0u64 as u64);
																																	break 'b74;
																																}
																															}
																															v360 = bsl_w(v318, v359, v334);
																															v346 = v360;
																															break 'b71;
																														} else {
																															v346 = v334;
																															break 'b71;
																														}
																													}
																													v347 = bsl_w(v305, v346, splat64(0u64 as u64));
																													v322 = v347;
																													break 'b65;
																												} else {
																													v322 = splat64(0u64 as u64);
																													break 'b65;
																												}
																											}
																											v323 = bsl_w(v281, v322, v297);
																											v309 = v323;
																											break 'b62;
																										} else {
																											v309 = v297;
																											break 'b62;
																										}
																									}
																									v310 = bsl_w(v268, v309, splat64(0u64 as u64));
																									v285 = v310;
																									break 'b56;
																								} else {
																									v285 = splat64(0u64 as u64);
																									break 'b56;
																								}
																							}
																							v286 = bsl_w(v244, v285, v260);
																							v272 = v286;
																							break 'b53;
																						} else {
																							v272 = v260;
																							break 'b53;
																						}
																					}
																					v273 = bsl_w(v231, v272, splat64(0u64 as u64));
																					v248 = v273;
																					break 'b47;
																				} else {
																					v248 = splat64(0u64 as u64);
																					break 'b47;
																				}
																			}
																			v249 = bsl_w(v207, v248, v223);
																			v235 = v249;
																			break 'b44;
																		} else {
																			v235 = v223;
																			break 'b44;
																		}
																	}
																	v236 = bsl_w(v194, v235, splat64(0u64 as u64));
																	v211 = v236;
																	break 'b38;
																} else {
																	v211 = splat64(0u64 as u64);
																	break 'b38;
																}
															}
															v212 = bsl_w(v170, v211, v186);
															v198 = v212;
															break 'b35;
														} else {
															v198 = v186;
															break 'b35;
														}
													}
													v199 = bsl_w(v157, v198, splat64(0u64 as u64));
													v174 = v199;
													break 'b29;
												} else {
													v174 = splat64(0u64 as u64);
													break 'b29;
												}
											}
											v175 = bsl_w(v133, v174, v149);
											v161 = v175;
											break 'b26;
										} else {
											v161 = v149;
											break 'b26;
										}
									}
									v162 = bsl_w(v120, v161, splat64(0u64 as u64));
									v137 = v162;
									break 'b20;
								} else {
									v137 = splat64(0u64 as u64);
									break 'b20;
								}
							}
							v138 = bsl_w(v96, v137, v112);
							v124 = v138;
							break 'b17;
						} else {
							v124 = v112;
							break 'b17;
						}
					}
					v125 = bsl_w(v81, v124, splat64(0u64 as u64));
					v100 = v125;
					break 'b11;
				} else {
					v100 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v101 = bsl_w(v61, v100, v73);
			v85 = v101;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	return add64(v85, cat_w((lo::<1, 2>(v51)), R([vdupq_n_u32(0); 1])));
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5a1736dff14ec31(cx: Cx) {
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
	if4d8211bdece4211(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5aab574a8154650(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic65a7f0ecd16d222(cx: Cx) {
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
	ib636ad5996003abd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic78608ee3b861ff0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i545204bb686230dc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ideec73d993175955(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7d09f8eadb0a1f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_counts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic846caa0c7b634e9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = i74e56e655e396d86(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a2, splat64(324u64 as u64)), v18);
			v29 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v18);
			v30 = if767742d7f7ac2e8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, splat(a4 as u32));
			v34 = lda_u32(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v53 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v44);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic85e1d3ee3fc890c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic88aa1b54ae7ae42(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v140: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v173: u32;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v187: u32;
	let mut v225: u32;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v240: R<1>;
	let mut v191: u32;
	let mut v194: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v214: R<1>;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v259: R<1>;
	let mut v195: R<1>;
	let mut v197: u32;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v251: u32;
	v15 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v15, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v15, v109);
		v111 = bic_r(v15, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v130);
				v133 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = v131.wrapping_add(324u64);
				v135 = (((v134 as u64)) as *const u32).read_unaligned();
				v136 = (((v134 as u64)) as *const u32).read_unaligned();
				v140 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v136 as u32), v92), splat(0u32 as u32))));
				if ((v133 == 0u32)) {
					v145 = (((v125.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v146 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v148 = (((v125.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v146));
					v153 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v150), 1);
					v154 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					(v158, v159, v160) = (v153, v154, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v133 == 1u32)) {
						v163 = (((v125.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v165 = add_r(splat(v163 as u32), mul_r(splat(4u32 as u32), v92));
						v168 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v165), 1);
						(v158, v159, v160) = (v168, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v133 == 2u32)) {
							'b30: {
								v173 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v173 == 1u32)) {
									v191 = (((v125.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
									v194 = v191;
									break 'b30;
								} else {
									v194 = 0u32;
									break 'b30;
								}
							}
							v195 = add_r(splat(v194 as u32), v92);
							v197 = (((v125.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v199 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v195));
							v202 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v199), 1);
							(v158, v159, v160) = (v202, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b31: {
								v177 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v178 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
								v180 = (((v125.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v178));
								v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v182), 1);
								v187 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v187 != 0u32)) {
									v205 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v205);
									v209 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
									v212 = ld_u32((0u64.wrapping_add((v206 as u64))) as *const u8, ix_on(v111, v209), 1);
									v216 = v212;
									break 'b31;
								} else {
									v214 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v216 = v214;
									break 'b31;
								}
							}
							v220 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v216), splat(1u32 as u32))));
							v223 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v220), 1);
							(v158, v159, v160) = (v185, v216, v223);
							break 'b13;
						}
					}
				}
			}
			'b22: {
				if v112 {
					if ((0u32 < v135)) {
						v225 = 0u32;
						'l27: loop {
							v226 = 4u32.wrapping_mul(v225);
							v227 = add_r(v140, splat(v226 as u32));
							{ let i = words1(v227); stj_u32(v111, splat(0u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v112 {
								v251 = v225.wrapping_add(1u32);
								if v112 {
									if ((v251 < v135)) {
										v225 = v251;
										continue 'l27;
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			v232 = add_r(v140, splat(0u32 as u32));
			{ let i = words1(v232); stj_u32(v111, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v236 = add_r(v140, splat(4u32 as u32));
			{ let i = words1(v236); stj_u32(v111, v159, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v240 = add_r(v140, splat(8u32 as u32));
			{ let i = words1(v240); stj_u32(v111, splat(1u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			if ((v135 > 4u32)) {
				v259 = add_r(v140, splat(16u32 as u32));
				{ let i = words1(v259); stj_u32(v111, v160, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8a76ee4996efa60(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	v0 = k;
	v8 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v9 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v10 = add64(a0, splat64(336u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words1(v9); let w1 = words1(v11); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words1(v9); let w1 = words1(v13); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v15 = add64(a0, splat64(240u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i23125c4eed41aee0(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		v25 = fla((cx.fp as u64).wrapping_add(12288), 32);
		i9acc581e0e096568(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v22, v15, v14, v8, v12);
		v27 = fla((cx.fp as u64).wrapping_add(18944), 32);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(18944), &v22, 32);
		v29 = fla((cx.fp as u64).wrapping_add(13824), 104);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 104), l64(v15), &v22, 104);
		v31 = fla((cx.fp as u64).wrapping_add(13864), 104);
		v32 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 104);
		v33 = fla((cx.fp as u64).wrapping_add(13920), 104);
		v34 = ld_u32(((cx.fp as u64).wrapping_add(13920)) as *const u8, iota(0), 104);
		id1040c819d6574d8(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v22, a0, v25, add_r(v32, mul_r(add_r(mul_r(add_r(mul_r(v14, v34), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8c980f32650587c(cx: Cx) {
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
	i98c76130163877fd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9022787d8da75b3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v14: R<1>;
	let mut v23: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v58: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: u32;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v246: u64;
	let mut v249: u64;
	let mut v252: u64;
	let mut v257: u32;
	let mut v265: u32;
	let mut v273: u32;
	let mut v276: u64;
	let mut v277: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v289: u32;
	let mut v297: u32;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<1>;
	let mut v311: u64;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v317: R<1>;
	let mut v319: R<1>;
	v14 = k;
	v23 = 0u32;
	v41 = add64(a0, splat64(184u64 as u64));
	v42 = lda_u64(v41, v14);
	v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v14);
	v45 = lda_u64(a1, v14);
	v47 = lda_u32(add64(v45, splat64(0u64 as u64)), v14);
	v48 = lda_u64(a1, v14);
	v50 = lda_u32(add64(v48, splat64(4u64 as u64)), v14);
	v51 = sub_r(v47, v50);
	(v53, v54, v55) = (v14, splat(0u32 as u32), splat(v23 as u32));
	'l1: loop {
		'b6: {
			v56 = any(&v53);
			if v56 {
				v100 = clt_r(v54, v44);
				v101 = and_r(v53, v100);
				v102 = any(&v101);
				if v102 {
					v105 = fla((cx.fp as u64).wrapping_add(13824), 64);
					v108 = add64(v105, mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v109 = lda_u64(v41, v101);
					v113 = lda_u8(add64(v109, cat_w(add_r(splat(32u32 as u32), v54), R([vdupq_n_u32(0); 1]))), v101);
					v116 = ceq_r(v113, splat(1u32 as u32));
					v117 = and_r(v101, v116);
					v118 = bic_r(v101, v116);
					v120 = bsl_r(v118, splat(65540u32 as u32), bsl_r(v117, splat(8u32 as u32), v55));
					sta_u32(v108, v101, v120);
					if v102 {
						v125 = bsl_r(v101, add_r(v54, splat(1u32 as u32)), v54);
						(v53, v54, v55) = (v101, v125, v120);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v58 = (cx.fp as u64).wrapping_add(15872);
		core::ptr::write_bytes((v58 as u64) as *mut u8, 0, 24);
		(((v58 as u64)) as *mut u32).write_unaligned(65540u32);
		v61 = (cx.fp as u64).wrapping_add(15876);
		(((v61 as u64)) as *mut u32).write_unaligned(8u32);
		v63 = (cx.fp as u64).wrapping_add(15880);
		(((v63 as u64)) as *mut u32).write_unaligned(4u32);
		v65 = (cx.fp as u64).wrapping_add(15884);
		(((v65 as u64)) as *mut u32).write_unaligned(4u32);
		v67 = (cx.fp as u64).wrapping_add(15888);
		(((v67 as u64)) as *mut u32).write_unaligned(4u32);
		v69 = (cx.fp as u64).wrapping_add(15892);
		(((v69 as u64)) as *mut u32).write_unaligned(4u32);
		v71 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::write_bytes((v71 as u64) as *mut u8, 0, 8);
		(((v71 as u64)) as *mut u32).write_unaligned(65540u32);
		v74 = (cx.fp as u64).wrapping_add(16644);
		(((v74 as u64)) as *mut u32).write_unaligned(4u32);
		v76 = fla((cx.fp as u64).wrapping_add(13824), 64);
		v77 = lda_u64(v41, v14);
		v79 = lda_u8(add64(v77, splat64(48u64 as u64)), v14);
		v80 = v79;
		v81 = (words1(v44)[first(&v14) & 15] as u32);
		v82 = (words1(v80)[first(&v14) & 15] as u32);
		v83 = (words1(v50)[first(&v14) & 15] as u32);
		v84 = ie22081f8b3aeeadc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v76, v81, v82, v83);
		v85 = (words1(v47)[first(&v14) & 15] as u32);
		v86 = ibd416fc2529d4948(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v58, 6u32, 0u32, v85);
		v87 = (words1(v51)[first(&v14) & 15] as u32);
		v88 = ibd416fc2529d4948(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v71, 2u32, 0u32, v87);
		v89 = ceq_r(v84, splat(4294967295u32 as u32));
		v91 = orr_r(v89, ceq_r(v86, splat(4294967295u32 as u32)));
		v94 = orr_r(v91, ceq_r(v88, splat(4294967295u32 as u32)));
		v95 = and_r(v14, v94);
		v96 = bic_r(v14, v95);
		v97 = any(&v96);
		if v97 {
			'b13: {
				v128 = add64(a0, splat64(200u64 as u64));
				v129 = lda_u32(v128, v96);
				v131 = cne_r(v129, splat(4294967295u32 as u32));
				v132 = and_r(v96, v131);
				v133 = any(&v132);
				if v133 {
					v136 = fla((cx.fp as u64).wrapping_add(17664), 80);
					v137 = lda_u32(v128, v132);
					v138 = fla((cx.fp as u64).wrapping_add(20224), 80);
					i31a1352caa5d387b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v132, a0, v137);
					v140 = fla((cx.fp as u64).wrapping_add(34304), 80);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(34304), &v132, 80);
					cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(20224), &v132, 80);
					v143 = lda_u32(v128, v132);
					v144 = lda_u32(v128, v132);
					v145 = ic59ec7a5fd4ec438(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v132, a0, v144);
					v147 = lda_u64(add64(v145, splat64(336u64 as u64)), v132);
					v148 = lo::<1, 2>(v147);
					v149 = fla((cx.fp as u64).wrapping_add(17712), 80);
					v150 = ld_u32(((cx.fp as u64).wrapping_add(17712)) as *const u8, iota(0), 80);
					v151 = add_r(v84, splat(8u32 as u32));
					{ let i = words1(v151); stj_u32(v132, v150, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v155 = add_r(v84, splat(208u32 as u32));
					{ let i = words1(v155); stj_u32(v132, v143, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v159 = add_r(v84, splat(144u32 as u32));
					v161 = add64(splat64(a2 as u64), cat_w(v159, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v159); stj_u64(v132, cat_w(v148, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(v84, splat(4u32 as u32));
					v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 1])));
					v167 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v132, v164), 1);
					{ let i = words1(v164); stj_u32(v132, orr_r(v167, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v172 = fla((cx.fp as u64).wrapping_add(17664), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v96, a0);
				v174 = fla((cx.fp as u64).wrapping_add(40960), 216);
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(40960), &v96, 216);
				v176 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 216);
				v177 = (((cx.fp as u64).wrapping_add(17664).wrapping_add(first(&v96) as u64 * 216)) as *const u32).read_unaligned();
				v178 = i5f46f7033dbabca5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v96, a2, a5, 1u32, v84, v177, true);
				v179 = ceq_r(v178, R([vdupq_n_u32(0); 1]));
				v180 = v179;
				v181 = bic_r(v96, v180);
				v182 = any(&v181);
				if v182 {
					v184 = i5f46f7033dbabca5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v181, a2, a5, 1u32, v86, 0u32, false);
					v186 = bsl_r(v181, ceq_r(v184, R([vdupq_n_u32(0); 1])), v179);
					v189 = v186;
					break 'b16;
				} else {
					v189 = v179;
					break 'b16;
				}
			}
			'b19: {
				v190 = v189;
				v191 = bic_r(v96, v190);
				v192 = any(&v191);
				if v192 {
					v194 = i5f46f7033dbabca5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v191, a2, a5, 1u32, v88, 0u32, false);
					v196 = bsl_r(v191, ceq_r(v194, R([vdupq_n_u32(0); 1])), v189);
					v199 = v196;
					break 'b19;
				} else {
					v199 = v189;
					break 'b19;
				}
			}
			v200 = v199;
			v201 = and_r(v96, v200);
			v202 = orr_r(v95, v201);
			v203 = bic_r(v96, v202);
			v204 = any(&v203);
			if v204 {
				'b24: {
					v206 = lda_u64(v41, v203);
					v208 = lda_u32(add64(v206, splat64(12u64 as u64)), v203);
					v209 = cne_r(v208, splat(0u32 as u32));
					v210 = ceq_r(v209, R([vdupq_n_u32(0); 1]));
					v211 = v210;
					v212 = and_r(v203, v211);
					v213 = any(&v212);
					if v213 {
						v216 = (words1(v50)[first(&v212) & 15] as u32);
						v217 = ib901185dec0f0b94(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v212, a2, a5, 1u32, v84, v216);
						v219 = bsl_r(v212, ceq_r(v217, R([vdupq_n_u32(0); 1])), v210);
						v222 = v219;
						break 'b24;
					} else {
						v222 = v210;
						break 'b24;
					}
				}
				'b27: {
					v223 = v222;
					v224 = bic_r(v203, v223);
					v225 = any(&v224);
					if v225 {
						v227 = (words1(v51)[first(&v224) & 15] as u32);
						v228 = ib901185dec0f0b94(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v224, a2, a5, 1u32, v88, v227);
						v230 = bsl_r(v224, ceq_r(v228, R([vdupq_n_u32(0); 1])), v222);
						v233 = v230;
						break 'b27;
					} else {
						v233 = v222;
						break 'b27;
					}
				}
				v234 = v233;
				v235 = and_r(v203, v234);
				v236 = orr_r(v202, v235);
				v237 = bic_r(v203, v236);
				v238 = any(&v237);
				if v238 {
					'b33: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v246 = a2.wrapping_add(336u64);
						(((v246 as u64)) as *mut u64).write_unaligned((l64(cat_w(v84, R([vdupq_n_u32(0); 1])))[last(&v237)] as u64));
						v249 = a2.wrapping_add(344u64);
						(((v249 as u64)) as *mut u64).write_unaligned((l64(cat_w(v86, R([vdupq_n_u32(0); 1])))[last(&v237)] as u64));
						v252 = a2.wrapping_add(352u64);
						(((v252 as u64)) as *mut u64).write_unaligned((l64(cat_w(v88, R([vdupq_n_u32(0); 1])))[last(&v237)] as u64));
						if v238 {
							v257 = 360u32;
							'l32: loop {
								(((a2.wrapping_add(((v257 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v238 {
									v265 = v257.wrapping_add(4u32);
									if v238 {
										if ((v265 < 432u32)) {
											v257 = v265;
											continue 'l32;
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								} else {
									break 'b33;
								}
							}
						} else {
							break 'b33;
						}
					}
					'b41: {
						if v238 {
							v273 = 0u32;
							'l40: loop {
								v276 = a2.wrapping_add(((432u32.wrapping_add(v273) as u64)));
								v277 = lda_u64(v41, v237);
								v280 = lda_u32(add64(v277, splat64(((v273 as u64)) as u64)), v237);
								(((v276 as u64)) as *mut u32).write_unaligned((words1(v280)[last(&v237)] as u32));
								if v238 {
									v289 = v273.wrapping_add(4u32);
									if v238 {
										if ((v289 < 128u32)) {
											v273 = v289;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					'b52: {
						v283 = v209;
						v284 = and_r(v237, v283);
						v285 = any(&v284);
						if v285 {
							v297 = (words1(v50)[first(&v284) & 15] as u32);
							v298 = i90caa2d9680d5fbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v284, a0, a2, v297, a5);
							v300 = ceq_r(v298, splat(4294967295u32 as u32));
							v301 = and_r(v284, v300);
							v302 = orr_r(v236, v301);
							v303 = bic_r(v284, v302);
							v304 = any(&v303);
							if v304 {
								v311 = a2.wrapping_add(392u64);
								(((v311 as u64)) as *mut u64).write_unaligned((l64(cat_w(v298, R([vdupq_n_u32(0); 1])))[last(&v303)] as u64));
								v307 = v302;
								break 'b52;
							} else {
								v307 = v302;
								break 'b52;
							}
						} else {
							v307 = v236;
							break 'b52;
						}
					}
					v308 = bic_r(v237, v307);
					v309 = any(&v308);
					if v309 {
						v317 = lda_u32(add64(a3, splat64(32u64 as u64)), v308);
						v319 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v308, a5, a4, cat_w(v317, R([vdupq_n_u32(0); 1])));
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
			return ;
		}
	}
}

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9641d3f24267265(cx: Cx) {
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
	i44e662cbb9e24a75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

