//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `delta_work`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26cd81afa912ab6b(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v24: R<1>;
	let mut v27: u64;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v117: R<2>;
	let mut v122: R<2>;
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
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v162: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v178: R<2>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v202: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v218: R<2>;
	let mut v230: bool;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v242: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v258: R<2>;
	let mut v270: bool;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v282: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v304: R<1>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v298: R<2>;
	let mut v310: bool;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v337: R<2>;
	let mut v322: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v338: R<2>;
	let mut v350: bool;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v377: R<2>;
	let mut v362: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v378: R<2>;
	let mut v390: bool;
	let mut v392: R<2>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v417: R<2>;
	let mut v402: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: R<1>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v418: R<2>;
	let mut v430: bool;
	let mut v432: R<2>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v442: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v464: R<1>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v458: R<2>;
	let mut v470: bool;
	let mut v472: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v497: R<2>;
	let mut v482: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v504: R<1>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v498: R<2>;
	let mut v510: bool;
	let mut v512: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v526: R<1>;
	let mut v527: R<2>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v537: R<2>;
	let mut v522: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v544: R<1>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v538: R<2>;
	let mut v550: bool;
	let mut v552: R<2>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v561: R<2>;
	let mut v564: R<2>;
	let mut v566: R<1>;
	let mut v567: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v577: R<2>;
	let mut v562: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v584: R<1>;
	let mut v586: R<2>;
	let mut v589: R<2>;
	let mut v578: R<2>;
	let mut v590: bool;
	let mut v592: R<2>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v606: R<1>;
	let mut v607: R<2>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v617: R<2>;
	let mut v602: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v624: R<1>;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v618: R<2>;
	let mut v630: bool;
	let mut v632: R<2>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v646: R<1>;
	let mut v647: R<2>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v657: R<2>;
	let mut v642: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v664: R<1>;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v658: R<2>;
	let mut v670: bool;
	let mut v672: R<2>;
	let mut v674: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v686: R<1>;
	let mut v687: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v697: R<2>;
	let mut v682: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v704: R<1>;
	let mut v706: R<2>;
	let mut v709: R<2>;
	let mut v698: R<2>;
	let mut v710: bool;
	let mut v712: R<2>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v721: R<2>;
	let mut v724: R<2>;
	let mut v726: R<1>;
	let mut v727: R<2>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v737: R<2>;
	let mut v722: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v744: R<1>;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v738: R<2>;
	let mut v750: bool;
	let mut v752: R<2>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v761: R<2>;
	let mut v764: R<2>;
	let mut v766: R<1>;
	let mut v767: R<2>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v777: R<2>;
	let mut v762: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v784: R<1>;
	let mut v786: R<2>;
	let mut v789: R<2>;
	let mut v778: R<2>;
	let mut v790: bool;
	let mut v792: R<2>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v801: R<2>;
	let mut v804: R<2>;
	let mut v806: R<1>;
	let mut v807: R<2>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v817: R<2>;
	let mut v802: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v824: R<1>;
	let mut v826: R<2>;
	let mut v829: R<2>;
	let mut v818: R<2>;
	let mut v830: bool;
	let mut v832: R<2>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v846: R<1>;
	let mut v847: R<2>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v857: R<2>;
	let mut v842: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v864: R<1>;
	let mut v866: R<2>;
	let mut v869: R<2>;
	let mut v858: R<2>;
	let mut v870: bool;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	'b5: {
		v24 = k;
		v27 = 0u64;
		v51 = (l64(a0)[first(&v24)] as u64);
		v53 = eq64(a0, splat64(v51 as u64));
		v54 = bic_r(v24, v53);
		v55 = any(&v54);
		if v55 {
			v57 = lda_u64(a0, v24);
			v58 = lda_u64(v57, v24);
			v59 = lda_u64(a0, v24);
			v60 = add64(v59, splat64(8u64 as u64));
			v64 = add64(v60, mul64(sub64(v58, splat64(1u64 as u64)), splat64(32u64 as u64)));
			v65 = eq64(v58, splat64(0u64 as u64));
			v66 = v65;
			v67 = bic_r(v24, v66);
			v68 = lda_u32(v64, v67);
			v71 = orr_r(v65, cne_r(v68, splat(4294967295u32 as u32)));
			v72 = and_r(v24, v71);
			v73 = bic_r(v24, v72);
			v74 = any(&v73);
			if v74 {
				'b8: {
					v80 = add64(a0, splat64(168u64 as u64));
					v81 = lda_u64(v80, v73);
					v83 = lda_u32(add64(v81, splat64(0u64 as u64)), v73);
					v84 = add64(v64, splat64(16u64 as u64));
					v85 = lda_u64(v84, v73);
					v89 = ceq_r(v83, (lo::<1, 2>(shr64(v85, (32u64 as u32) % 64))));
					v90 = and_r(v73, v89);
					v91 = bic_r(v73, v89);
					v92 = any(&v90);
					if v92 {
						v96 = lda_u64(add64(a0, splat64(8u64 as u64)), v90);
						v97 = lda_u64(v80, v90);
						v99 = lda_u32(add64(v97, splat64(4u64 as u64)), v90);
						v101 = sub64(v96, cat_w(v99, R([vdupq_n_u32(0); 1])));
						v104 = v101;
						break 'b8;
					} else {
						v104 = splat64(v27 as u64);
						break 'b8;
					}
				}
				'b13: {
					v105 = any(&v91);
					if v105 {
						'b16: {
							v107 = lda_u64(v80, v91);
							v109 = lda_u32(add64(v107, splat64(0u64 as u64)), v91);
							v111 = ceq_r(v109, splat(0u32 as u32));
							v112 = bic_r(v91, v111);
							v113 = any(&v112);
							if v113 {
								'b17: {
									v124 = lda_u64(v80, v112);
									v126 = lda_u32(add64(v124, splat64(8u64 as u64)), v112);
									v127 = lda_u64(v84, v112);
									v131 = ceq_r(v126, (lo::<1, 2>(shr64(v127, (32u64 as u32) % 64))));
									v132 = and_r(v112, v131);
									v133 = bic_r(v112, v131);
									v134 = any(&v132);
									if v134 {
										v141 = lda_u64(add64(a0, splat64(16u64 as u64)), v132);
										v142 = lda_u64(v80, v132);
										v144 = lda_u32(add64(v142, splat64(12u64 as u64)), v132);
										v146 = sub64(v141, cat_w(v144, R([vdupq_n_u32(0); 1])));
										v149 = v146;
										break 'b17;
									} else {
										v149 = splat64(v27 as u64);
										break 'b17;
									}
								}
								'b22: {
									v150 = any(&v133);
									if v150 {
										'b25: {
											v152 = lda_u64(v80, v133);
											v154 = lda_u32(add64(v152, splat64(8u64 as u64)), v133);
											v156 = ceq_r(v154, splat(0u32 as u32));
											v157 = bic_r(v133, v156);
											v158 = any(&v157);
											if v158 {
												'b26: {
													v164 = lda_u64(v80, v157);
													v166 = lda_u32(add64(v164, splat64(16u64 as u64)), v157);
													v167 = lda_u64(v84, v157);
													v171 = ceq_r(v166, (lo::<1, 2>(shr64(v167, (32u64 as u32) % 64))));
													v172 = and_r(v157, v171);
													v173 = bic_r(v157, v171);
													v174 = any(&v172);
													if v174 {
														v181 = lda_u64(add64(a0, splat64(24u64 as u64)), v172);
														v182 = lda_u64(v80, v172);
														v184 = lda_u32(add64(v182, splat64(20u64 as u64)), v172);
														v186 = sub64(v181, cat_w(v184, R([vdupq_n_u32(0); 1])));
														v189 = v186;
														break 'b26;
													} else {
														v189 = splat64(v27 as u64);
														break 'b26;
													}
												}
												'b31: {
													v190 = any(&v173);
													if v190 {
														'b34: {
															v192 = lda_u64(v80, v173);
															v194 = lda_u32(add64(v192, splat64(16u64 as u64)), v173);
															v196 = ceq_r(v194, splat(0u32 as u32));
															v197 = bic_r(v173, v196);
															v198 = any(&v197);
															if v198 {
																'b35: {
																	v204 = lda_u64(v80, v197);
																	v206 = lda_u32(add64(v204, splat64(24u64 as u64)), v197);
																	v207 = lda_u64(v84, v197);
																	v211 = ceq_r(v206, (lo::<1, 2>(shr64(v207, (32u64 as u32) % 64))));
																	v212 = and_r(v197, v211);
																	v213 = bic_r(v197, v211);
																	v214 = any(&v212);
																	if v214 {
																		v221 = lda_u64(add64(a0, splat64(32u64 as u64)), v212);
																		v222 = lda_u64(v80, v212);
																		v224 = lda_u32(add64(v222, splat64(28u64 as u64)), v212);
																		v226 = sub64(v221, cat_w(v224, R([vdupq_n_u32(0); 1])));
																		v229 = v226;
																		break 'b35;
																	} else {
																		v229 = splat64(v27 as u64);
																		break 'b35;
																	}
																}
																'b40: {
																	v230 = any(&v213);
																	if v230 {
																		'b43: {
																			v232 = lda_u64(v80, v213);
																			v234 = lda_u32(add64(v232, splat64(24u64 as u64)), v213);
																			v236 = ceq_r(v234, splat(0u32 as u32));
																			v237 = bic_r(v213, v236);
																			v238 = any(&v237);
																			if v238 {
																				'b44: {
																					v244 = lda_u64(v80, v237);
																					v246 = lda_u32(add64(v244, splat64(32u64 as u64)), v237);
																					v247 = lda_u64(v84, v237);
																					v251 = ceq_r(v246, (lo::<1, 2>(shr64(v247, (32u64 as u32) % 64))));
																					v252 = and_r(v237, v251);
																					v253 = bic_r(v237, v251);
																					v254 = any(&v252);
																					if v254 {
																						v261 = lda_u64(add64(a0, splat64(40u64 as u64)), v252);
																						v262 = lda_u64(v80, v252);
																						v264 = lda_u32(add64(v262, splat64(36u64 as u64)), v252);
																						v266 = sub64(v261, cat_w(v264, R([vdupq_n_u32(0); 1])));
																						v269 = v266;
																						break 'b44;
																					} else {
																						v269 = splat64(v27 as u64);
																						break 'b44;
																					}
																				}
																				'b49: {
																					v270 = any(&v253);
																					if v270 {
																						'b52: {
																							v272 = lda_u64(v80, v253);
																							v274 = lda_u32(add64(v272, splat64(32u64 as u64)), v253);
																							v276 = ceq_r(v274, splat(0u32 as u32));
																							v277 = bic_r(v253, v276);
																							v278 = any(&v277);
																							if v278 {
																								'b53: {
																									v284 = lda_u64(v80, v277);
																									v286 = lda_u32(add64(v284, splat64(40u64 as u64)), v277);
																									v287 = lda_u64(v84, v277);
																									v291 = ceq_r(v286, (lo::<1, 2>(shr64(v287, (32u64 as u32) % 64))));
																									v292 = and_r(v277, v291);
																									v293 = bic_r(v277, v291);
																									v294 = any(&v292);
																									if v294 {
																										v301 = lda_u64(add64(a0, splat64(48u64 as u64)), v292);
																										v302 = lda_u64(v80, v292);
																										v304 = lda_u32(add64(v302, splat64(44u64 as u64)), v292);
																										v306 = sub64(v301, cat_w(v304, R([vdupq_n_u32(0); 1])));
																										v309 = v306;
																										break 'b53;
																									} else {
																										v309 = splat64(v27 as u64);
																										break 'b53;
																									}
																								}
																								'b58: {
																									v310 = any(&v293);
																									if v310 {
																										'b61: {
																											v312 = lda_u64(v80, v293);
																											v314 = lda_u32(add64(v312, splat64(40u64 as u64)), v293);
																											v316 = ceq_r(v314, splat(0u32 as u32));
																											v317 = bic_r(v293, v316);
																											v318 = any(&v317);
																											if v318 {
																												'b62: {
																													v324 = lda_u64(v80, v317);
																													v326 = lda_u32(add64(v324, splat64(48u64 as u64)), v317);
																													v327 = lda_u64(v84, v317);
																													v331 = ceq_r(v326, (lo::<1, 2>(shr64(v327, (32u64 as u32) % 64))));
																													v332 = and_r(v317, v331);
																													v333 = bic_r(v317, v331);
																													v334 = any(&v332);
																													if v334 {
																														v341 = lda_u64(add64(a0, splat64(56u64 as u64)), v332);
																														v342 = lda_u64(v80, v332);
																														v344 = lda_u32(add64(v342, splat64(52u64 as u64)), v332);
																														v346 = sub64(v341, cat_w(v344, R([vdupq_n_u32(0); 1])));
																														v349 = v346;
																														break 'b62;
																													} else {
																														v349 = splat64(v27 as u64);
																														break 'b62;
																													}
																												}
																												'b67: {
																													v350 = any(&v333);
																													if v350 {
																														'b70: {
																															v352 = lda_u64(v80, v333);
																															v354 = lda_u32(add64(v352, splat64(48u64 as u64)), v333);
																															v356 = ceq_r(v354, splat(0u32 as u32));
																															v357 = bic_r(v333, v356);
																															v358 = any(&v357);
																															if v358 {
																																'b71: {
																																	v364 = lda_u64(v80, v357);
																																	v366 = lda_u32(add64(v364, splat64(56u64 as u64)), v357);
																																	v367 = lda_u64(v84, v357);
																																	v371 = ceq_r(v366, (lo::<1, 2>(shr64(v367, (32u64 as u32) % 64))));
																																	v372 = and_r(v357, v371);
																																	v373 = bic_r(v357, v371);
																																	v374 = any(&v372);
																																	if v374 {
																																		v381 = lda_u64(add64(a0, splat64(64u64 as u64)), v372);
																																		v382 = lda_u64(v80, v372);
																																		v384 = lda_u32(add64(v382, splat64(60u64 as u64)), v372);
																																		v386 = sub64(v381, cat_w(v384, R([vdupq_n_u32(0); 1])));
																																		v389 = v386;
																																		break 'b71;
																																	} else {
																																		v389 = splat64(v27 as u64);
																																		break 'b71;
																																	}
																																}
																																'b76: {
																																	v390 = any(&v373);
																																	if v390 {
																																		'b79: {
																																			v392 = lda_u64(v80, v373);
																																			v394 = lda_u32(add64(v392, splat64(56u64 as u64)), v373);
																																			v396 = ceq_r(v394, splat(0u32 as u32));
																																			v397 = bic_r(v373, v396);
																																			v398 = any(&v397);
																																			if v398 {
																																				'b80: {
																																					v404 = lda_u64(v80, v397);
																																					v406 = lda_u32(add64(v404, splat64(64u64 as u64)), v397);
																																					v407 = lda_u64(v84, v397);
																																					v411 = ceq_r(v406, (lo::<1, 2>(shr64(v407, (32u64 as u32) % 64))));
																																					v412 = and_r(v397, v411);
																																					v413 = bic_r(v397, v411);
																																					v414 = any(&v412);
																																					if v414 {
																																						v421 = lda_u64(add64(a0, splat64(72u64 as u64)), v412);
																																						v422 = lda_u64(v80, v412);
																																						v424 = lda_u32(add64(v422, splat64(68u64 as u64)), v412);
																																						v426 = sub64(v421, cat_w(v424, R([vdupq_n_u32(0); 1])));
																																						v429 = v426;
																																						break 'b80;
																																					} else {
																																						v429 = splat64(v27 as u64);
																																						break 'b80;
																																					}
																																				}
																																				'b85: {
																																					v430 = any(&v413);
																																					if v430 {
																																						'b88: {
																																							v432 = lda_u64(v80, v413);
																																							v434 = lda_u32(add64(v432, splat64(64u64 as u64)), v413);
																																							v436 = ceq_r(v434, splat(0u32 as u32));
																																							v437 = bic_r(v413, v436);
																																							v438 = any(&v437);
																																							if v438 {
																																								'b89: {
																																									v444 = lda_u64(v80, v437);
																																									v446 = lda_u32(add64(v444, splat64(72u64 as u64)), v437);
																																									v447 = lda_u64(v84, v437);
																																									v451 = ceq_r(v446, (lo::<1, 2>(shr64(v447, (32u64 as u32) % 64))));
																																									v452 = and_r(v437, v451);
																																									v453 = bic_r(v437, v451);
																																									v454 = any(&v452);
																																									if v454 {
																																										v461 = lda_u64(add64(a0, splat64(80u64 as u64)), v452);
																																										v462 = lda_u64(v80, v452);
																																										v464 = lda_u32(add64(v462, splat64(76u64 as u64)), v452);
																																										v466 = sub64(v461, cat_w(v464, R([vdupq_n_u32(0); 1])));
																																										v469 = v466;
																																										break 'b89;
																																									} else {
																																										v469 = splat64(v27 as u64);
																																										break 'b89;
																																									}
																																								}
																																								'b94: {
																																									v470 = any(&v453);
																																									if v470 {
																																										'b97: {
																																											v472 = lda_u64(v80, v453);
																																											v474 = lda_u32(add64(v472, splat64(72u64 as u64)), v453);
																																											v476 = ceq_r(v474, splat(0u32 as u32));
																																											v477 = bic_r(v453, v476);
																																											v478 = any(&v477);
																																											if v478 {
																																												'b98: {
																																													v484 = lda_u64(v80, v477);
																																													v486 = lda_u32(add64(v484, splat64(80u64 as u64)), v477);
																																													v487 = lda_u64(v84, v477);
																																													v491 = ceq_r(v486, (lo::<1, 2>(shr64(v487, (32u64 as u32) % 64))));
																																													v492 = and_r(v477, v491);
																																													v493 = bic_r(v477, v491);
																																													v494 = any(&v492);
																																													if v494 {
																																														v501 = lda_u64(add64(a0, splat64(88u64 as u64)), v492);
																																														v502 = lda_u64(v80, v492);
																																														v504 = lda_u32(add64(v502, splat64(84u64 as u64)), v492);
																																														v506 = sub64(v501, cat_w(v504, R([vdupq_n_u32(0); 1])));
																																														v509 = v506;
																																														break 'b98;
																																													} else {
																																														v509 = splat64(v27 as u64);
																																														break 'b98;
																																													}
																																												}
																																												'b103: {
																																													v510 = any(&v493);
																																													if v510 {
																																														'b106: {
																																															v512 = lda_u64(v80, v493);
																																															v514 = lda_u32(add64(v512, splat64(80u64 as u64)), v493);
																																															v516 = ceq_r(v514, splat(0u32 as u32));
																																															v517 = bic_r(v493, v516);
																																															v518 = any(&v517);
																																															if v518 {
																																																'b107: {
																																																	v524 = lda_u64(v80, v517);
																																																	v526 = lda_u32(add64(v524, splat64(88u64 as u64)), v517);
																																																	v527 = lda_u64(v84, v517);
																																																	v531 = ceq_r(v526, (lo::<1, 2>(shr64(v527, (32u64 as u32) % 64))));
																																																	v532 = and_r(v517, v531);
																																																	v533 = bic_r(v517, v531);
																																																	v534 = any(&v532);
																																																	if v534 {
																																																		v541 = lda_u64(add64(a0, splat64(96u64 as u64)), v532);
																																																		v542 = lda_u64(v80, v532);
																																																		v544 = lda_u32(add64(v542, splat64(92u64 as u64)), v532);
																																																		v546 = sub64(v541, cat_w(v544, R([vdupq_n_u32(0); 1])));
																																																		v549 = v546;
																																																		break 'b107;
																																																	} else {
																																																		v549 = splat64(v27 as u64);
																																																		break 'b107;
																																																	}
																																																}
																																																'b112: {
																																																	v550 = any(&v533);
																																																	if v550 {
																																																		'b115: {
																																																			v552 = lda_u64(v80, v533);
																																																			v554 = lda_u32(add64(v552, splat64(88u64 as u64)), v533);
																																																			v556 = ceq_r(v554, splat(0u32 as u32));
																																																			v557 = bic_r(v533, v556);
																																																			v558 = any(&v557);
																																																			if v558 {
																																																				'b116: {
																																																					v564 = lda_u64(v80, v557);
																																																					v566 = lda_u32(add64(v564, splat64(96u64 as u64)), v557);
																																																					v567 = lda_u64(v84, v557);
																																																					v571 = ceq_r(v566, (lo::<1, 2>(shr64(v567, (32u64 as u32) % 64))));
																																																					v572 = and_r(v557, v571);
																																																					v573 = bic_r(v557, v571);
																																																					v574 = any(&v572);
																																																					if v574 {
																																																						v581 = lda_u64(add64(a0, splat64(104u64 as u64)), v572);
																																																						v582 = lda_u64(v80, v572);
																																																						v584 = lda_u32(add64(v582, splat64(100u64 as u64)), v572);
																																																						v586 = sub64(v581, cat_w(v584, R([vdupq_n_u32(0); 1])));
																																																						v589 = v586;
																																																						break 'b116;
																																																					} else {
																																																						v589 = splat64(v27 as u64);
																																																						break 'b116;
																																																					}
																																																				}
																																																				'b121: {
																																																					v590 = any(&v573);
																																																					if v590 {
																																																						'b124: {
																																																							v592 = lda_u64(v80, v573);
																																																							v594 = lda_u32(add64(v592, splat64(96u64 as u64)), v573);
																																																							v596 = ceq_r(v594, splat(0u32 as u32));
																																																							v597 = bic_r(v573, v596);
																																																							v598 = any(&v597);
																																																							if v598 {
																																																								'b125: {
																																																									v604 = lda_u64(v80, v597);
																																																									v606 = lda_u32(add64(v604, splat64(104u64 as u64)), v597);
																																																									v607 = lda_u64(v84, v597);
																																																									v611 = ceq_r(v606, (lo::<1, 2>(shr64(v607, (32u64 as u32) % 64))));
																																																									v612 = and_r(v597, v611);
																																																									v613 = bic_r(v597, v611);
																																																									v614 = any(&v612);
																																																									if v614 {
																																																										v621 = lda_u64(add64(a0, splat64(112u64 as u64)), v612);
																																																										v622 = lda_u64(v80, v612);
																																																										v624 = lda_u32(add64(v622, splat64(108u64 as u64)), v612);
																																																										v626 = sub64(v621, cat_w(v624, R([vdupq_n_u32(0); 1])));
																																																										v629 = v626;
																																																										break 'b125;
																																																									} else {
																																																										v629 = splat64(v27 as u64);
																																																										break 'b125;
																																																									}
																																																								}
																																																								'b130: {
																																																									v630 = any(&v613);
																																																									if v630 {
																																																										'b133: {
																																																											v632 = lda_u64(v80, v613);
																																																											v634 = lda_u32(add64(v632, splat64(104u64 as u64)), v613);
																																																											v636 = ceq_r(v634, splat(0u32 as u32));
																																																											v637 = bic_r(v613, v636);
																																																											v638 = any(&v637);
																																																											if v638 {
																																																												'b134: {
																																																													v644 = lda_u64(v80, v637);
																																																													v646 = lda_u32(add64(v644, splat64(112u64 as u64)), v637);
																																																													v647 = lda_u64(v84, v637);
																																																													v651 = ceq_r(v646, (lo::<1, 2>(shr64(v647, (32u64 as u32) % 64))));
																																																													v652 = and_r(v637, v651);
																																																													v653 = bic_r(v637, v651);
																																																													v654 = any(&v652);
																																																													if v654 {
																																																														v661 = lda_u64(add64(a0, splat64(120u64 as u64)), v652);
																																																														v662 = lda_u64(v80, v652);
																																																														v664 = lda_u32(add64(v662, splat64(116u64 as u64)), v652);
																																																														v666 = sub64(v661, cat_w(v664, R([vdupq_n_u32(0); 1])));
																																																														v669 = v666;
																																																														break 'b134;
																																																													} else {
																																																														v669 = splat64(v27 as u64);
																																																														break 'b134;
																																																													}
																																																												}
																																																												'b139: {
																																																													v670 = any(&v653);
																																																													if v670 {
																																																														'b142: {
																																																															v672 = lda_u64(v80, v653);
																																																															v674 = lda_u32(add64(v672, splat64(112u64 as u64)), v653);
																																																															v676 = ceq_r(v674, splat(0u32 as u32));
																																																															v677 = bic_r(v653, v676);
																																																															v678 = any(&v677);
																																																															if v678 {
																																																																'b143: {
																																																																	v684 = lda_u64(v80, v677);
																																																																	v686 = lda_u32(add64(v684, splat64(120u64 as u64)), v677);
																																																																	v687 = lda_u64(v84, v677);
																																																																	v691 = ceq_r(v686, (lo::<1, 2>(shr64(v687, (32u64 as u32) % 64))));
																																																																	v692 = and_r(v677, v691);
																																																																	v693 = bic_r(v677, v691);
																																																																	v694 = any(&v692);
																																																																	if v694 {
																																																																		v701 = lda_u64(add64(a0, splat64(128u64 as u64)), v692);
																																																																		v702 = lda_u64(v80, v692);
																																																																		v704 = lda_u32(add64(v702, splat64(124u64 as u64)), v692);
																																																																		v706 = sub64(v701, cat_w(v704, R([vdupq_n_u32(0); 1])));
																																																																		v709 = v706;
																																																																		break 'b143;
																																																																	} else {
																																																																		v709 = splat64(v27 as u64);
																																																																		break 'b143;
																																																																	}
																																																																}
																																																																'b148: {
																																																																	v710 = any(&v693);
																																																																	if v710 {
																																																																		'b151: {
																																																																			v712 = lda_u64(v80, v693);
																																																																			v714 = lda_u32(add64(v712, splat64(120u64 as u64)), v693);
																																																																			v716 = ceq_r(v714, splat(0u32 as u32));
																																																																			v717 = bic_r(v693, v716);
																																																																			v718 = any(&v717);
																																																																			if v718 {
																																																																				'b152: {
																																																																					v724 = lda_u64(v80, v717);
																																																																					v726 = lda_u32(add64(v724, splat64(128u64 as u64)), v717);
																																																																					v727 = lda_u64(v84, v717);
																																																																					v731 = ceq_r(v726, (lo::<1, 2>(shr64(v727, (32u64 as u32) % 64))));
																																																																					v732 = and_r(v717, v731);
																																																																					v733 = bic_r(v717, v731);
																																																																					v734 = any(&v732);
																																																																					if v734 {
																																																																						v741 = lda_u64(add64(a0, splat64(136u64 as u64)), v732);
																																																																						v742 = lda_u64(v80, v732);
																																																																						v744 = lda_u32(add64(v742, splat64(132u64 as u64)), v732);
																																																																						v746 = sub64(v741, cat_w(v744, R([vdupq_n_u32(0); 1])));
																																																																						v749 = v746;
																																																																						break 'b152;
																																																																					} else {
																																																																						v749 = splat64(v27 as u64);
																																																																						break 'b152;
																																																																					}
																																																																				}
																																																																				'b157: {
																																																																					v750 = any(&v733);
																																																																					if v750 {
																																																																						'b160: {
																																																																							v752 = lda_u64(v80, v733);
																																																																							v754 = lda_u32(add64(v752, splat64(128u64 as u64)), v733);
																																																																							v756 = ceq_r(v754, splat(0u32 as u32));
																																																																							v757 = bic_r(v733, v756);
																																																																							v758 = any(&v757);
																																																																							if v758 {
																																																																								'b161: {
																																																																									v764 = lda_u64(v80, v757);
																																																																									v766 = lda_u32(add64(v764, splat64(136u64 as u64)), v757);
																																																																									v767 = lda_u64(v84, v757);
																																																																									v771 = ceq_r(v766, (lo::<1, 2>(shr64(v767, (32u64 as u32) % 64))));
																																																																									v772 = and_r(v757, v771);
																																																																									v773 = bic_r(v757, v771);
																																																																									v774 = any(&v772);
																																																																									if v774 {
																																																																										v781 = lda_u64(add64(a0, splat64(144u64 as u64)), v772);
																																																																										v782 = lda_u64(v80, v772);
																																																																										v784 = lda_u32(add64(v782, splat64(140u64 as u64)), v772);
																																																																										v786 = sub64(v781, cat_w(v784, R([vdupq_n_u32(0); 1])));
																																																																										v789 = v786;
																																																																										break 'b161;
																																																																									} else {
																																																																										v789 = splat64(v27 as u64);
																																																																										break 'b161;
																																																																									}
																																																																								}
																																																																								'b166: {
																																																																									v790 = any(&v773);
																																																																									if v790 {
																																																																										'b169: {
																																																																											v792 = lda_u64(v80, v773);
																																																																											v794 = lda_u32(add64(v792, splat64(136u64 as u64)), v773);
																																																																											v796 = ceq_r(v794, splat(0u32 as u32));
																																																																											v797 = bic_r(v773, v796);
																																																																											v798 = any(&v797);
																																																																											if v798 {
																																																																												'b170: {
																																																																													v804 = lda_u64(v80, v797);
																																																																													v806 = lda_u32(add64(v804, splat64(144u64 as u64)), v797);
																																																																													v807 = lda_u64(v84, v797);
																																																																													v811 = ceq_r(v806, (lo::<1, 2>(shr64(v807, (32u64 as u32) % 64))));
																																																																													v812 = and_r(v797, v811);
																																																																													v813 = bic_r(v797, v811);
																																																																													v814 = any(&v812);
																																																																													if v814 {
																																																																														v821 = lda_u64(add64(a0, splat64(152u64 as u64)), v812);
																																																																														v822 = lda_u64(v80, v812);
																																																																														v824 = lda_u32(add64(v822, splat64(148u64 as u64)), v812);
																																																																														v826 = sub64(v821, cat_w(v824, R([vdupq_n_u32(0); 1])));
																																																																														v829 = v826;
																																																																														break 'b170;
																																																																													} else {
																																																																														v829 = splat64(v27 as u64);
																																																																														break 'b170;
																																																																													}
																																																																												}
																																																																												'b175: {
																																																																													v830 = any(&v813);
																																																																													if v830 {
																																																																														'b178: {
																																																																															v832 = lda_u64(v80, v813);
																																																																															v834 = lda_u32(add64(v832, splat64(144u64 as u64)), v813);
																																																																															v836 = ceq_r(v834, splat(0u32 as u32));
																																																																															v837 = bic_r(v813, v836);
																																																																															v838 = any(&v837);
																																																																															if v838 {
																																																																																'b179: {
																																																																																	v844 = lda_u64(v80, v837);
																																																																																	v846 = lda_u32(add64(v844, splat64(152u64 as u64)), v837);
																																																																																	v847 = lda_u64(v84, v837);
																																																																																	v851 = ceq_r(v846, (lo::<1, 2>(shr64(v847, (32u64 as u32) % 64))));
																																																																																	v852 = and_r(v837, v851);
																																																																																	v853 = bic_r(v837, v851);
																																																																																	v854 = any(&v852);
																																																																																	if v854 {
																																																																																		v861 = lda_u64(add64(a0, splat64(160u64 as u64)), v852);
																																																																																		v862 = lda_u64(v80, v852);
																																																																																		v864 = lda_u32(add64(v862, splat64(156u64 as u64)), v852);
																																																																																		v866 = sub64(v861, cat_w(v864, R([vdupq_n_u32(0); 1])));
																																																																																		v869 = v866;
																																																																																		break 'b179;
																																																																																	} else {
																																																																																		v869 = splat64(v27 as u64);
																																																																																		break 'b179;
																																																																																	}
																																																																																}
																																																																																'b182: {
																																																																																	v870 = any(&v853);
																																																																																	if v870 {
																																																																																		v872 = bsl_w(v853, splat64(0u64 as u64), v869);
																																																																																		v875 = v872;
																																																																																		break 'b182;
																																																																																	} else {
																																																																																		v875 = v869;
																																																																																		break 'b182;
																																																																																	}
																																																																																}
																																																																																v876 = bsl_w(v837, v875, splat64(0u64 as u64));
																																																																																v857 = v876;
																																																																																break 'b178;
																																																																															} else {
																																																																																v857 = splat64(0u64 as u64);
																																																																																break 'b178;
																																																																															}
																																																																														}
																																																																														v858 = bsl_w(v813, v857, v829);
																																																																														v841 = v858;
																																																																														break 'b175;
																																																																													} else {
																																																																														v841 = v829;
																																																																														break 'b175;
																																																																													}
																																																																												}
																																																																												v842 = bsl_w(v797, v841, splat64(0u64 as u64));
																																																																												v817 = v842;
																																																																												break 'b169;
																																																																											} else {
																																																																												v817 = splat64(0u64 as u64);
																																																																												break 'b169;
																																																																											}
																																																																										}
																																																																										v818 = bsl_w(v773, v817, v789);
																																																																										v801 = v818;
																																																																										break 'b166;
																																																																									} else {
																																																																										v801 = v789;
																																																																										break 'b166;
																																																																									}
																																																																								}
																																																																								v802 = bsl_w(v757, v801, splat64(0u64 as u64));
																																																																								v777 = v802;
																																																																								break 'b160;
																																																																							} else {
																																																																								v777 = splat64(0u64 as u64);
																																																																								break 'b160;
																																																																							}
																																																																						}
																																																																						v778 = bsl_w(v733, v777, v749);
																																																																						v761 = v778;
																																																																						break 'b157;
																																																																					} else {
																																																																						v761 = v749;
																																																																						break 'b157;
																																																																					}
																																																																				}
																																																																				v762 = bsl_w(v717, v761, splat64(0u64 as u64));
																																																																				v737 = v762;
																																																																				break 'b151;
																																																																			} else {
																																																																				v737 = splat64(0u64 as u64);
																																																																				break 'b151;
																																																																			}
																																																																		}
																																																																		v738 = bsl_w(v693, v737, v709);
																																																																		v721 = v738;
																																																																		break 'b148;
																																																																	} else {
																																																																		v721 = v709;
																																																																		break 'b148;
																																																																	}
																																																																}
																																																																v722 = bsl_w(v677, v721, splat64(0u64 as u64));
																																																																v697 = v722;
																																																																break 'b142;
																																																															} else {
																																																																v697 = splat64(0u64 as u64);
																																																																break 'b142;
																																																															}
																																																														}
																																																														v698 = bsl_w(v653, v697, v669);
																																																														v681 = v698;
																																																														break 'b139;
																																																													} else {
																																																														v681 = v669;
																																																														break 'b139;
																																																													}
																																																												}
																																																												v682 = bsl_w(v637, v681, splat64(0u64 as u64));
																																																												v657 = v682;
																																																												break 'b133;
																																																											} else {
																																																												v657 = splat64(0u64 as u64);
																																																												break 'b133;
																																																											}
																																																										}
																																																										v658 = bsl_w(v613, v657, v629);
																																																										v641 = v658;
																																																										break 'b130;
																																																									} else {
																																																										v641 = v629;
																																																										break 'b130;
																																																									}
																																																								}
																																																								v642 = bsl_w(v597, v641, splat64(0u64 as u64));
																																																								v617 = v642;
																																																								break 'b124;
																																																							} else {
																																																								v617 = splat64(0u64 as u64);
																																																								break 'b124;
																																																							}
																																																						}
																																																						v618 = bsl_w(v573, v617, v589);
																																																						v601 = v618;
																																																						break 'b121;
																																																					} else {
																																																						v601 = v589;
																																																						break 'b121;
																																																					}
																																																				}
																																																				v602 = bsl_w(v557, v601, splat64(0u64 as u64));
																																																				v577 = v602;
																																																				break 'b115;
																																																			} else {
																																																				v577 = splat64(0u64 as u64);
																																																				break 'b115;
																																																			}
																																																		}
																																																		v578 = bsl_w(v533, v577, v549);
																																																		v561 = v578;
																																																		break 'b112;
																																																	} else {
																																																		v561 = v549;
																																																		break 'b112;
																																																	}
																																																}
																																																v562 = bsl_w(v517, v561, splat64(0u64 as u64));
																																																v537 = v562;
																																																break 'b106;
																																															} else {
																																																v537 = splat64(0u64 as u64);
																																																break 'b106;
																																															}
																																														}
																																														v538 = bsl_w(v493, v537, v509);
																																														v521 = v538;
																																														break 'b103;
																																													} else {
																																														v521 = v509;
																																														break 'b103;
																																													}
																																												}
																																												v522 = bsl_w(v477, v521, splat64(0u64 as u64));
																																												v497 = v522;
																																												break 'b97;
																																											} else {
																																												v497 = splat64(0u64 as u64);
																																												break 'b97;
																																											}
																																										}
																																										v498 = bsl_w(v453, v497, v469);
																																										v481 = v498;
																																										break 'b94;
																																									} else {
																																										v481 = v469;
																																										break 'b94;
																																									}
																																								}
																																								v482 = bsl_w(v437, v481, splat64(0u64 as u64));
																																								v457 = v482;
																																								break 'b88;
																																							} else {
																																								v457 = splat64(0u64 as u64);
																																								break 'b88;
																																							}
																																						}
																																						v458 = bsl_w(v413, v457, v429);
																																						v441 = v458;
																																						break 'b85;
																																					} else {
																																						v441 = v429;
																																						break 'b85;
																																					}
																																				}
																																				v442 = bsl_w(v397, v441, splat64(0u64 as u64));
																																				v417 = v442;
																																				break 'b79;
																																			} else {
																																				v417 = splat64(0u64 as u64);
																																				break 'b79;
																																			}
																																		}
																																		v418 = bsl_w(v373, v417, v389);
																																		v401 = v418;
																																		break 'b76;
																																	} else {
																																		v401 = v389;
																																		break 'b76;
																																	}
																																}
																																v402 = bsl_w(v357, v401, splat64(0u64 as u64));
																																v377 = v402;
																																break 'b70;
																															} else {
																																v377 = splat64(0u64 as u64);
																																break 'b70;
																															}
																														}
																														v378 = bsl_w(v333, v377, v349);
																														v361 = v378;
																														break 'b67;
																													} else {
																														v361 = v349;
																														break 'b67;
																													}
																												}
																												v362 = bsl_w(v317, v361, splat64(0u64 as u64));
																												v337 = v362;
																												break 'b61;
																											} else {
																												v337 = splat64(0u64 as u64);
																												break 'b61;
																											}
																										}
																										v338 = bsl_w(v293, v337, v309);
																										v321 = v338;
																										break 'b58;
																									} else {
																										v321 = v309;
																										break 'b58;
																									}
																								}
																								v322 = bsl_w(v277, v321, splat64(0u64 as u64));
																								v297 = v322;
																								break 'b52;
																							} else {
																								v297 = splat64(0u64 as u64);
																								break 'b52;
																							}
																						}
																						v298 = bsl_w(v253, v297, v269);
																						v281 = v298;
																						break 'b49;
																					} else {
																						v281 = v269;
																						break 'b49;
																					}
																				}
																				v282 = bsl_w(v237, v281, splat64(0u64 as u64));
																				v257 = v282;
																				break 'b43;
																			} else {
																				v257 = splat64(0u64 as u64);
																				break 'b43;
																			}
																		}
																		v258 = bsl_w(v213, v257, v229);
																		v241 = v258;
																		break 'b40;
																	} else {
																		v241 = v229;
																		break 'b40;
																	}
																}
																v242 = bsl_w(v197, v241, splat64(0u64 as u64));
																v217 = v242;
																break 'b34;
															} else {
																v217 = splat64(0u64 as u64);
																break 'b34;
															}
														}
														v218 = bsl_w(v173, v217, v189);
														v201 = v218;
														break 'b31;
													} else {
														v201 = v189;
														break 'b31;
													}
												}
												v202 = bsl_w(v157, v201, splat64(0u64 as u64));
												v177 = v202;
												break 'b25;
											} else {
												v177 = splat64(0u64 as u64);
												break 'b25;
											}
										}
										v178 = bsl_w(v133, v177, v149);
										v161 = v178;
										break 'b22;
									} else {
										v161 = v149;
										break 'b22;
									}
								}
								v162 = bsl_w(v112, v161, splat64(0u64 as u64));
								v137 = v162;
								break 'b16;
							} else {
								v137 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						v138 = bsl_w(v91, v137, v104);
						v116 = v138;
						break 'b13;
					} else {
						v116 = v104;
						break 'b13;
					}
				}
				v117 = lda_u64(v84, v73);
				v122 = bsl_w(v73, add64(add64(v116, cat_w((lo::<1, 2>(v117)), R([vdupq_n_u32(0); 1]))), splat64(320u64 as u64)), splat64(0u64 as u64));
				v78 = v122;
				break 'b5;
			} else {
				v78 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v76 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v51);
			v78 = splat64(v76 as u64);
			break 'b5;
		}
	}
	return v78;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27163e963c681c5d(cx: Cx) {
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
	ib05f24070455b199(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2722869cf6defae2(cx: Cx) {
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
	i6b5489ce24b88a1c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2774eb5b5548b2bf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u64;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v274: R<2>;
	let mut v278: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v306: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 100352);
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(16u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 208);
					v128 = fla(cx.fp as u64 + 26624, 208);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v129, v130, false);
					v132 = fla(cx.fp as u64 + 102912, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v124, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 83456, 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 40960, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v192 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v124);
					v196 = lda_u32(add64(v190, splat64(24u64 as u64)), v124);
					v198 = clt_r(v196, v194);
					v199 = bic_r(v124, v198);
					v200 = bsl_r(v199, splat(0u32 as u32), v194);
					v202 = clt_r(v95, v200);
					v203 = and_r(v124, v202);
					v204 = bic_r(v124, v202);
					v205 = any(&v203);
					if v205 {
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
						v208 = fla(cx.fp as u64 + 85504, 16);
						v209 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u64(v203, v209, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v211 = fla(cx.fp as u64 + 85512, 16);
						v212 = fla(cx.fp as u64 + 83480, 64);
						v213 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v213, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v215 = fla(cx.fp as u64 + 85516, 16);
						v216 = fla(cx.fp as u64 + 83500, 64);
						v217 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v217, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v219 = fla(cx.fp as u64 + 86016, 16);
						cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v203, 16);
						v221 = fla(cx.fp as u64 + 44544, 16);
						cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v203, 16);
						v223 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v224 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v225 = fla(cx.fp as u64 + 33296, 64);
						v226 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						v227 = fla(cx.fp as u64 + 33300, 64);
						v228 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
						v230 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						v232 = lda_u32(add64(v230, splat64(0u64 as u64)), v203);
						v233 = (((cx.fp as u64 + 33296).wrapping_add(first(&v203) as u64 * 64)) as *const u32).read_unaligned();
						i71322bc4ca3a2198(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v203, v221, v223, 24u32, v224, v233, v228, v232, v95);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v237 = any(&v204);
				if v237 {
					'b23: {
						v239 = fla(cx.fp as u64 + 54016, 472);
						v240 = (l64(v127)[first(&v204)] as u64);
						v242 = eq64(v127, splat64(v240 as u64));
						v243 = bic_r(v204, v242);
						v244 = (l64(v159)[first(&v204)] as u64);
						v246 = eq64(v159, splat64(v244 as u64));
						v247 = bic_r(v204, v246);
						v248 = orr_r(v243, v247);
						v249 = any(&v248);
						if v249 {
							icd90bafd3a7bf594(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127, v159);
							v253 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						} else {
							i2a5175db0ec3e0bc(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240, v244);
							v257 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						}
					}
					'b26: {
						v260 = fla(cx.fp as u64 + 45056, 280);
						v261 = (l64(v160)[first(&v204)] as u64);
						v263 = eq64(v160, splat64(v261 as u64));
						v264 = bic_r(v204, v263);
						v265 = (l64(v239)[first(&v204)] as u64);
						v267 = eq64(v239, splat64(v265 as u64));
						v268 = bic_r(v204, v267);
						v269 = orr_r(v264, v268);
						v270 = orr_r(v269, v247);
						v271 = any(&v270);
						if v271 {
							i5e27b1c11fa3d46e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v160, v239, v159);
							v274 = fla(cx.fp as u64 + 111104, 280);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v204, 280);
							break 'b26;
						} else {
							i98ce5c6c4580df03(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v261, v265, v244);
							v278 = (cx.fp as u64 + 111104);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v278 as u64); 16], &v204, 280);
							break 'b26;
						}
					}
					'b29: {
						v281 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v282 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v283 = fla(cx.fp as u64 + 37656, 104);
						v284 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v285 = fla(cx.fp as u64 + 37660, 104);
						v286 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
						v287 = fla(cx.fp as u64 + 69120, 216);
						v288 = any(&v243);
						if v288 {
							id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v291 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						} else {
							ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v295 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						}
					}
					'b32: {
						v298 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
						v299 = fla(cx.fp as u64 + 76032, 216);
						if v288 {
							id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v302 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						} else {
							ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v306 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						}
					}
					v310 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v311 = add_r(v298, v310);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v204, 64);
					v313 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v315 = lda_u32(add64(v313, splat64(4u64 as u64)), v204);
					v316 = mul_r(v311, v315);
					i20f9cea8a1fb8715(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v260, v281, 32u32, v282, v284, v286, v316, sub_r(v95, v200));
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
		ie7f4c744af14a330(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27a1308acd348751(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
			v16 = lda_u32(add64(a0, splat64(336u64 as u64)), v0);
			v21 = lda_u32(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = ifeb0949c5b49df6d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i6037db44a094cab2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27e6ebc5e02326b8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v19 as u32));
			v22 = lda_u32(add64(v20, splat64(320u64 as u64)), v4);
			v23 = add_r(splat(320u32 as u32), v22);
			v25 = lda_u32(add64(v20, splat64(616u64 as u64)), v4);
			v27 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v23, v25).0[r], vdupq_n_s32(-2))));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v32 = cgt_r(v30, splat(0u32 as u32));
	v33 = and_r(v4, v32);
	return bsl_r(v33, v30, splat(0u32 as u32));
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27e88aa41c5f8389(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v166: R<1>;
	let mut v167: u32;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v198: u32;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v247: R<2>;
	let mut v256: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v271: R<1>;
	let mut v269: R<1>;
	let mut v281: u32;
	let mut v272: R<2>;
	let mut v273: u64;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	v24 = k;
	v54 = 0u32;
	v68 = (l64(a3)[first(&v24)] as u64);
	v70 = eq64(a3, splat64(v68 as u64));
	v71 = bic_r(v24, v70);
	v72 = any(&v71);
	if v72 {
		v74 = (cx.fp as u64 + 7936);
		v75 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v77 = (cx.fp as u64 + 40960);
		{ let f = [(v77 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v75 as u64) as *mut u8, 176); }
		{ let f = [(v75 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v74 as u64) as *mut u8, 176); }
		v80 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
		v82 = ceq_r(v80, splat(4294967295u32 as u32));
		v83 = and_r(v24, v82);
		v84 = bic_r(v24, v83);
		v85 = any(&v84);
		if v85 {
			'b7: {
				v89 = (words1(v80)[first(&v84)] as u32);
				v90 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v84, a5, a3, v89);
				v92 = lda_u32(add64(a3, splat64(12u64 as u64)), v84);
				v97 = bsl_w(v84, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v80, v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = mul64(cat_w(mul_r(v80, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v105 = bsl_w(v84, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v84, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v90), splat(16u32 as u32)), a28);
				v111 = lda_u32(a3, v84);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v84);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v84, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v84, v136);
			v138 = orr_r(v83, v137);
			v139 = bic_r(v84, v138);
			v140 = any(&v139);
			if v140 {
				'b13: {
					v143 = lda_u32(add64(v97, splat64(40u64 as u64)), v139);
					v144 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v143);
					v146 = lda_u32(add64(v97, splat64(36u64 as u64)), v139);
					v147 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v146);
					v148 = fla(cx.fp as u64 + 20480, 16);
					v150 = lda_u32(add64(v97, splat64(32u64 as u64)), v139);
					v151 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v150);
					v152 = fla(cx.fp as u64 + 24320, 16);
					zro(at((cx.fp as u64 + 24320), iota(0), 16), &v139, 16);
					{ let i = words1(iota(0)); stj_u64(v139, v151, |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v155 = fla(cx.fp as u64 + 24328, 16);
					v157 = lda_u32(add64(v151, splat64(40u64 as u64)), v139);
					{ let i = words1(iota(0)); stj_u32(v139, v157, |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v159 = fla(cx.fp as u64 + 25088, 16);
					cpy(at((cx.fp as u64 + 25088), iota(0), 16), at((cx.fp as u64 + 24320), iota(0), 16), &v139, 16);
					v161 = fla(cx.fp as u64 + 20992, 16);
					cpy(at((cx.fp as u64 + 20992), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v139, 16);
					cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 20992), iota(0), 16), &v139, 16);
					if v140 {
						(v166, v167, v168) = (splat(v54 as u32), 0u32, splat(v54 as u32));
						'l12: loop {
							v169 = fla(cx.fp as u64 + 21760, 24);
							v171 = lda_u32(add64(v147, splat64(332u64 as u64)), v139);
							v172 = bsl_r(v139, v171, v166);
							v174 = add_r(sub_r(v172, splat(24u32 as u32)), splat(v167 as u32));
							v175 = fla(cx.fp as u64 + 22528, 24);
							v176 = (l64(v147)[first(&v139)] as u64);
							i6b160cc2acb95006(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v176, v174);
							v178 = fla(cx.fp as u64 + 26624, 24);
							cpy(at((cx.fp as u64 + 22528), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v139, 24);
							cpy(at((cx.fp as u64 + 21760), iota(0), 24), at((cx.fp as u64 + 22528), iota(0), 24), &v139, 24);
							v181 = id357fb94f14aa513(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v169);
							v182 = i4246b37f3ce0f70b(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v148, v169, v181);
							v186 = add64(v144, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v167)) as u64)) as u64));
							v188 = ceq_r(v182, splat(4294967295u32 as u32));
							v189 = and_r(v139, v188);
							v190 = bic_r(v139, v188);
							v192 = bsl_r(v190, v182, bsl_r(v189, splat(0u32 as u32), v168));
							sta_u32(v186, v139, v192);
							if v140 {
								v198 = v167.wrapping_add(1u32);
								if v140 {
									if ((v198 < 24u32)) {
										(v166, v167, v168) = (v172, v198, v192);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				'b21: {
					if v140 {
						(v206, v207, v208) = (0u32, splat(v54 as u32), splat(v54 as u32));
						'l20: loop {
							'b28: {
								if ((v206 != 0u32)) {
									if ((v206 != 111u32)) {
										'b33: {
											v247 = fla(cx.fp as u64 + 22016, 24);
											if ((v206 < 111u32)) {
												v266 = bsl_r(v139, splat(v206.wrapping_sub(1u32) as u32), v207);
												v271 = v266;
												break 'b33;
											} else {
												v269 = bsl_r(v139, splat(v206.wrapping_sub(2u32) as u32), v207);
												v271 = v269;
												break 'b33;
											}
										}
										v272 = fla(cx.fp as u64 + 22784, 24);
										v273 = (l64(v147)[first(&v139)] as u64);
										i6b160cc2acb95006(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v273, v271);
										v275 = fla(cx.fp as u64 + 26624, 24);
										cpy(at((cx.fp as u64 + 22784), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v139, 24);
										cpy(at((cx.fp as u64 + 22016), iota(0), 24), at((cx.fp as u64 + 22784), iota(0), 24), &v139, 24);
										v278 = id357fb94f14aa513(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v247);
										v279 = i4246b37f3ce0f70b(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v148, v247, v278);
										(v251, v252) = (v279, v271);
										break 'b28;
									} else {
										(v251, v252) = (splat(4294967295u32 as u32), v207);
										break 'b28;
									}
								} else {
									(v251, v252) = (splat(4294967295u32 as u32), v207);
									break 'b28;
								}
							}
							v256 = add64(v144, splat64(((576u32.wrapping_add(4u32.wrapping_mul(v206)) as u64)) as u64));
							v258 = ceq_r(v251, splat(4294967295u32 as u32));
							v259 = and_r(v139, v258);
							v260 = bic_r(v139, v258);
							v262 = bsl_r(v260, v251, bsl_r(v259, splat(0u32 as u32), v208));
							sta_u32(v256, v139, v262);
							if v140 {
								v281 = v206.wrapping_add(1u32);
								if v140 {
									if ((v281 < 156u32)) {
										(v206, v207, v208) = (v281, v252, v262);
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
				sta_u32(add64(v144, splat64(452u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(456u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(460u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(464u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(468u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(472u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(476u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(480u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(496u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(500u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(508u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(512u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(520u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(528u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(536u64 as u64)), v139, splat(0u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2fce82dae81c029d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v68, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i288761d33b7eebc5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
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
							v134 = idbab005bbf743714(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v103, v125, v76, v129, v133);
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
							v176 = ic6a531a2cb1ea7cf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v151, v169, v76, v175);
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
				cpy(at((cx.fp as u64 + 21248), iota(0), 472), at((cx.fp as u64 + 3584), iota(0), 472), &v108, 472);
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
		i4d953856dc54c144(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v28, v32, v37, a3, a4);
		return ;
	}
}

