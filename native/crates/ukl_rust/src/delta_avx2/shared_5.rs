//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `blk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16518c53672f6c45(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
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
		v49 = i84da7d291bc123a5(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, a1);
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

/// `fx_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16afd95ad9d3b1fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v3: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	v3 = k;
	v20 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v22 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v25 = (cx.fp as u64).wrapping_add(3072);
	(((v25.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v25.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v25.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v25.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v25.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v25.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v20);
	(((v25.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v25.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v25.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i173b6fa84f5c9b53(cx: Cx) {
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
	i548061a81850f967(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1762aff27a6847cf(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: u64;
	let mut v70: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v72: R<1>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17711bee17d37f5c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i80c2dc0c873c25a3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i83580684c67d8ad3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i178944d333a6b79a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words1(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words1(v154)[first(&v58) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i179f2d2d3d384ff1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v19: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b4: {
		v0 = k;
		v12 = 0u32;
		v19 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v23 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v19)), a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (l64(a0)[first(&v43) & 7] as u64);
					v45 = (l64(a1)[first(&v43) & 7] as u64);
					v46 = (l64(a2)[first(&v43) & 7] as u64);
					v47 = (words1(a7)[first(&v43) & 7] as u32);
					v48 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, v44, v45, v46, a6, v47);
					v49 = bsl_r(v43, splat(v48 as u32), v36);
					v50 = bic_r(v34, v43);
					(v34, v35, v36) = (v50, v43, v49);
					continue 'l3;
				} else {
					v52 = bsl_r(v27, v36, v24);
					v32 = v52;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i184d1f6a4f384c01(cx: Cx) {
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
	ia06ff61cdb71dd8b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1853103939719717(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: u8;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u8;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v10, v5);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v14, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v14, v13);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v32, v31);
						continue 'l1;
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18a1e98f10a2eebc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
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
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1950b8396eb8b00e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = ie361317693818e00(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i197c7e60515e1078(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i7708cf0a7f4fd31b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `desc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1989f9e95840fcda(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `merge_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19cec6d3e26d80a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v119: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: bool;
	let mut v188: bool;
	let mut v185: u32;
	let mut v186: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v198: u32;
	let mut v199: bool;
	let mut v206: bool;
	let mut v203: u32;
	let mut v204: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(93184);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			'b16: {
				v122 = fla((cx.fp as u64).wrapping_add(20992), 208);
				v123 = fla((cx.fp as u64).wrapping_add(27648), 208);
				i7ed4fbee080c084e(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v67, v70, false);
				v125 = fla((cx.fp as u64).wrapping_add(95744), 208);
				cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(95744), &v7, 208);
				cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
				v129 = ld_u32(((cx.fp as u64).wrapping_add(27648).wrapping_add(204u64)) as *const u8, iota(0), 208);
				v130 = fla((cx.fp as u64).wrapping_add(34304), 64);
				v131 = v67.wrapping_add(4u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v132);
				v134 = fla((cx.fp as u64).wrapping_add(36352), 64);
				icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v133, v129);
				v136 = fla((cx.fp as u64).wrapping_add(79360), 64);
				cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(79360), &v7, 64);
				cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
				v139 = (((v131 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v53, v139);
				i30c3c5eca716d334(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v130, a30, a31, a27);
				v142 = cne_r(a30, splat(0u32 as u32));
				v143 = v142;
				v144 = bic_r(v7, v143);
				v145 = any(&v144);
				if v145 {
					v147 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v144, 64);
					v149 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v150 = (((cx.fp as u64).wrapping_add(76288).wrapping_add(first(&v144) as u64 * 64)) as *const u64).read_unaligned();
					v152 = (((v150.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v154 = bsl_r(v144, splat(if ((v152 != 0u32)) { u32::MAX } else { 0 }), v142);
					v157 = v154;
					break 'b16;
				} else {
					v157 = v142;
					break 'b16;
				}
			}
			v158 = v157;
			v159 = and_r(v7, v158);
			v160 = bic_r(v7, v159);
			v161 = any(&v160);
			if v161 {
				'b21: {
					v163 = fla((cx.fp as u64).wrapping_add(38656), 104);
					v165 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v166 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v53, v165);
					v167 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v160, 64);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v171 = lda_u32(add64(v169, splat64(4u64 as u64)), v160);
					v172 = fla((cx.fp as u64).wrapping_add(41984), 104);
					ifdb118156619a81e(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v166, v122, v171);
					v174 = fla((cx.fp as u64).wrapping_add(101888), 104);
					cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(101888), &v160, 104);
					cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v160, 104);
					i88ddafc21f3dde10(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v130, v140, v163, 2u32, v78);
					v178 = v78.wrapping_add(360u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = (v179 != 0u32);
					if v180 {
						v188 = v180;
						break 'b21;
					} else {
						v185 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v186 = (v185 != 0u32);
						v188 = v186;
						break 'b21;
					}
				}
				'b24: {
					if ((!v188)) {
						v191 = fla((cx.fp as u64).wrapping_add(45312), 472);
						ibc011d547067a762(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v140);
						v193 = fla((cx.fp as u64).wrapping_add(113152), 472);
						cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(113152), &v160, 472);
						ibd8d0f8e42903f1f(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v140, v191, v78);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v198 = (((v178 as u64)) as *const u32).read_unaligned();
					v199 = (v198 != 0u32);
					if v199 {
						v206 = v199;
						break 'b27;
					} else {
						v203 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v204 = (v203 != 0u32);
						v206 = v204;
						break 'b27;
					}
				}
				if ((!v206)) {
					v209 = fla((cx.fp as u64).wrapping_add(60416), 472);
					ibc011d547067a762(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v140);
					v211 = fla((cx.fp as u64).wrapping_add(113152), 472);
					cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(113152), &v160, 472);
					i335d677a32e8ec93(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v160, v122, v140, v209, v78);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a0a0d277da17bd8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a524cb08654e7ad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v16: bool;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v60: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v49: u32;
	let mut v50: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v52: u32;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v98: u32;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u32;
	let mut v81: bool;
	let mut v84: bool;
	let mut v87: bool;
	let mut v93: bool;
	let mut v91: bool;
	let mut v94: bool;
	'b4: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		if ((0u32 <= a3)) {
			(v19, v20, v21) = (0u32, v16, v12);
			'l3: loop {
				'b9: {
					v23 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v35 = (((a0.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v28)) as u64))) as u64)) as *const u32).read_unaligned();
					v39 = (((a0.wrapping_add(((v35.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v40 = (1u32 < v39);
					if v40 {
						v60 = (v19 < a3);
						if v60 {
							v63 = v60;
							break 'b9;
						} else {
							v66 = (1u32 < a4);
							v63 = v66;
							break 'b9;
						}
					} else {
						v63 = v40;
						break 'b9;
					}
				}
				'b13: {
					if v63 {
						(v49, v50, v51) = (1u32, v20, v21);
						'l12: loop {
							'b18: {
								v52 = i6be7be692617f40e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v19, v49);
								if ((v52 == a5)) {
									v70 = orr_r(v51, v4);
									(v73, v74) = (v70, false);
									break 'b18;
								} else {
									(v73, v74) = (v51, v50);
									break 'b18;
								}
							}
							v75 = bic_r(v4, v73);
							v76 = any(&v75);
							if v76 {
								v78 = v49.wrapping_add(1u32);
								if v76 {
									'b31: {
										v81 = (v78 < v39);
										if v81 {
											'b32: {
												v84 = (v19 < a3);
												if v84 {
													v93 = v84;
													break 'b32;
												} else {
													v91 = if any(&v75) { ((v78 < a4)) } else { v84 };
													v93 = v91;
													break 'b32;
												}
											}
											v94 = if any(&v75) { v93 } else { v81 };
											v87 = v94;
											break 'b31;
										} else {
											v87 = v81;
											break 'b31;
										}
									}
									if v87 {
										(v49, v50, v51) = (v78, v74, v73);
										continue 'l12;
									} else {
										(v55, v56) = (v73, v74);
										break 'b13;
									}
								} else {
									(v55, v56) = (v73, v74);
									break 'b13;
								}
							} else {
								(v55, v56) = (v73, v74);
								break 'b13;
							}
						}
					} else {
						(v55, v56) = (v21, v20);
						break 'b13;
					}
				}
				v57 = bic_r(v4, v55);
				v58 = any(&v57);
				if v58 {
					v98 = v19.wrapping_add(1u32);
					if v58 {
						if ((v98 <= a3)) {
							(v19, v20, v21) = (v98, v56, v55);
							continue 'l3;
						} else {
							(v42, v43) = (v55, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v55, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v55, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v12, v16);
			break 'b4;
		}
	}
	v44 = bic_r(v4, v42);
	return (if any(&v44) { true } else { v43 });
}

