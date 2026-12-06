//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `delta_work`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc5de3134446c879(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v24: R<1>;
	let mut v29: u64;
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
		v29 = 0u64;
		v51 = (l64(a0)[first(&v24) & 15] as u64);
		v53 = eq64(a0, splat64(v51 as u64));
		v54 = bic_r(v24, v53);
		v55 = any(&v54);
		if v55 {
			v57 = lda_u64(a0, v24);
			v58 = lda_u64_o(v57, v24);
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
					v83 = lda_u32_o(add64(v81, splat64(0u64 as u64)), v73);
					v84 = add64(v64, splat64(16u64 as u64));
					v85 = lda_u64(v84, v73);
					v89 = ceq_r(v83, (lo::<1, 2>(shr64(v85, (32u64 as u32) % 64))));
					v90 = and_r(v73, v89);
					v91 = bic_r(v73, v89);
					v92 = any(&v90);
					if v92 {
						v96 = lda_u64(add64(a0, splat64(8u64 as u64)), v90);
						v97 = lda_u64(v80, v90);
						v99 = lda_u32_o(add64(v97, splat64(4u64 as u64)), v90);
						v101 = sub64(v96, cat_w(v99, R([vdupq_n_u32(0); 1])));
						v104 = v101;
						break 'b8;
					} else {
						v104 = splat64(v29 as u64);
						break 'b8;
					}
				}
				'b13: {
					v105 = any(&v91);
					if v105 {
						'b16: {
							v107 = lda_u64(v80, v91);
							v109 = lda_u32_o(add64(v107, splat64(0u64 as u64)), v91);
							v111 = ceq_r(v109, splat(0u32 as u32));
							v112 = bic_r(v91, v111);
							v113 = any(&v112);
							if v113 {
								'b17: {
									v124 = lda_u64(v80, v112);
									v126 = lda_u32_o(add64(v124, splat64(8u64 as u64)), v112);
									v127 = lda_u64(v84, v112);
									v131 = ceq_r(v126, (lo::<1, 2>(shr64(v127, (32u64 as u32) % 64))));
									v132 = and_r(v112, v131);
									v133 = bic_r(v112, v131);
									v134 = any(&v132);
									if v134 {
										v141 = lda_u64(add64(a0, splat64(16u64 as u64)), v132);
										v142 = lda_u64(v80, v132);
										v144 = lda_u32_o(add64(v142, splat64(12u64 as u64)), v132);
										v146 = sub64(v141, cat_w(v144, R([vdupq_n_u32(0); 1])));
										v149 = v146;
										break 'b17;
									} else {
										v149 = splat64(v29 as u64);
										break 'b17;
									}
								}
								'b22: {
									v150 = any(&v133);
									if v150 {
										'b25: {
											v152 = lda_u64(v80, v133);
											v154 = lda_u32_o(add64(v152, splat64(8u64 as u64)), v133);
											v156 = ceq_r(v154, splat(0u32 as u32));
											v157 = bic_r(v133, v156);
											v158 = any(&v157);
											if v158 {
												'b26: {
													v164 = lda_u64(v80, v157);
													v166 = lda_u32_o(add64(v164, splat64(16u64 as u64)), v157);
													v167 = lda_u64(v84, v157);
													v171 = ceq_r(v166, (lo::<1, 2>(shr64(v167, (32u64 as u32) % 64))));
													v172 = and_r(v157, v171);
													v173 = bic_r(v157, v171);
													v174 = any(&v172);
													if v174 {
														v181 = lda_u64(add64(a0, splat64(24u64 as u64)), v172);
														v182 = lda_u64(v80, v172);
														v184 = lda_u32_o(add64(v182, splat64(20u64 as u64)), v172);
														v186 = sub64(v181, cat_w(v184, R([vdupq_n_u32(0); 1])));
														v189 = v186;
														break 'b26;
													} else {
														v189 = splat64(v29 as u64);
														break 'b26;
													}
												}
												'b31: {
													v190 = any(&v173);
													if v190 {
														'b34: {
															v192 = lda_u64(v80, v173);
															v194 = lda_u32_o(add64(v192, splat64(16u64 as u64)), v173);
															v196 = ceq_r(v194, splat(0u32 as u32));
															v197 = bic_r(v173, v196);
															v198 = any(&v197);
															if v198 {
																'b35: {
																	v204 = lda_u64(v80, v197);
																	v206 = lda_u32_o(add64(v204, splat64(24u64 as u64)), v197);
																	v207 = lda_u64(v84, v197);
																	v211 = ceq_r(v206, (lo::<1, 2>(shr64(v207, (32u64 as u32) % 64))));
																	v212 = and_r(v197, v211);
																	v213 = bic_r(v197, v211);
																	v214 = any(&v212);
																	if v214 {
																		v221 = lda_u64(add64(a0, splat64(32u64 as u64)), v212);
																		v222 = lda_u64(v80, v212);
																		v224 = lda_u32_o(add64(v222, splat64(28u64 as u64)), v212);
																		v226 = sub64(v221, cat_w(v224, R([vdupq_n_u32(0); 1])));
																		v229 = v226;
																		break 'b35;
																	} else {
																		v229 = splat64(v29 as u64);
																		break 'b35;
																	}
																}
																'b40: {
																	v230 = any(&v213);
																	if v230 {
																		'b43: {
																			v232 = lda_u64(v80, v213);
																			v234 = lda_u32_o(add64(v232, splat64(24u64 as u64)), v213);
																			v236 = ceq_r(v234, splat(0u32 as u32));
																			v237 = bic_r(v213, v236);
																			v238 = any(&v237);
																			if v238 {
																				'b44: {
																					v244 = lda_u64(v80, v237);
																					v246 = lda_u32_o(add64(v244, splat64(32u64 as u64)), v237);
																					v247 = lda_u64(v84, v237);
																					v251 = ceq_r(v246, (lo::<1, 2>(shr64(v247, (32u64 as u32) % 64))));
																					v252 = and_r(v237, v251);
																					v253 = bic_r(v237, v251);
																					v254 = any(&v252);
																					if v254 {
																						v261 = lda_u64(add64(a0, splat64(40u64 as u64)), v252);
																						v262 = lda_u64(v80, v252);
																						v264 = lda_u32_o(add64(v262, splat64(36u64 as u64)), v252);
																						v266 = sub64(v261, cat_w(v264, R([vdupq_n_u32(0); 1])));
																						v269 = v266;
																						break 'b44;
																					} else {
																						v269 = splat64(v29 as u64);
																						break 'b44;
																					}
																				}
																				'b49: {
																					v270 = any(&v253);
																					if v270 {
																						'b52: {
																							v272 = lda_u64(v80, v253);
																							v274 = lda_u32_o(add64(v272, splat64(32u64 as u64)), v253);
																							v276 = ceq_r(v274, splat(0u32 as u32));
																							v277 = bic_r(v253, v276);
																							v278 = any(&v277);
																							if v278 {
																								'b53: {
																									v284 = lda_u64(v80, v277);
																									v286 = lda_u32_o(add64(v284, splat64(40u64 as u64)), v277);
																									v287 = lda_u64(v84, v277);
																									v291 = ceq_r(v286, (lo::<1, 2>(shr64(v287, (32u64 as u32) % 64))));
																									v292 = and_r(v277, v291);
																									v293 = bic_r(v277, v291);
																									v294 = any(&v292);
																									if v294 {
																										v301 = lda_u64(add64(a0, splat64(48u64 as u64)), v292);
																										v302 = lda_u64(v80, v292);
																										v304 = lda_u32_o(add64(v302, splat64(44u64 as u64)), v292);
																										v306 = sub64(v301, cat_w(v304, R([vdupq_n_u32(0); 1])));
																										v309 = v306;
																										break 'b53;
																									} else {
																										v309 = splat64(v29 as u64);
																										break 'b53;
																									}
																								}
																								'b58: {
																									v310 = any(&v293);
																									if v310 {
																										'b61: {
																											v312 = lda_u64(v80, v293);
																											v314 = lda_u32_o(add64(v312, splat64(40u64 as u64)), v293);
																											v316 = ceq_r(v314, splat(0u32 as u32));
																											v317 = bic_r(v293, v316);
																											v318 = any(&v317);
																											if v318 {
																												'b62: {
																													v324 = lda_u64(v80, v317);
																													v326 = lda_u32_o(add64(v324, splat64(48u64 as u64)), v317);
																													v327 = lda_u64(v84, v317);
																													v331 = ceq_r(v326, (lo::<1, 2>(shr64(v327, (32u64 as u32) % 64))));
																													v332 = and_r(v317, v331);
																													v333 = bic_r(v317, v331);
																													v334 = any(&v332);
																													if v334 {
																														v341 = lda_u64(add64(a0, splat64(56u64 as u64)), v332);
																														v342 = lda_u64(v80, v332);
																														v344 = lda_u32_o(add64(v342, splat64(52u64 as u64)), v332);
																														v346 = sub64(v341, cat_w(v344, R([vdupq_n_u32(0); 1])));
																														v349 = v346;
																														break 'b62;
																													} else {
																														v349 = splat64(v29 as u64);
																														break 'b62;
																													}
																												}
																												'b67: {
																													v350 = any(&v333);
																													if v350 {
																														'b70: {
																															v352 = lda_u64(v80, v333);
																															v354 = lda_u32_o(add64(v352, splat64(48u64 as u64)), v333);
																															v356 = ceq_r(v354, splat(0u32 as u32));
																															v357 = bic_r(v333, v356);
																															v358 = any(&v357);
																															if v358 {
																																'b71: {
																																	v364 = lda_u64(v80, v357);
																																	v366 = lda_u32_o(add64(v364, splat64(56u64 as u64)), v357);
																																	v367 = lda_u64(v84, v357);
																																	v371 = ceq_r(v366, (lo::<1, 2>(shr64(v367, (32u64 as u32) % 64))));
																																	v372 = and_r(v357, v371);
																																	v373 = bic_r(v357, v371);
																																	v374 = any(&v372);
																																	if v374 {
																																		v381 = lda_u64(add64(a0, splat64(64u64 as u64)), v372);
																																		v382 = lda_u64(v80, v372);
																																		v384 = lda_u32_o(add64(v382, splat64(60u64 as u64)), v372);
																																		v386 = sub64(v381, cat_w(v384, R([vdupq_n_u32(0); 1])));
																																		v389 = v386;
																																		break 'b71;
																																	} else {
																																		v389 = splat64(v29 as u64);
																																		break 'b71;
																																	}
																																}
																																'b76: {
																																	v390 = any(&v373);
																																	if v390 {
																																		'b79: {
																																			v392 = lda_u64(v80, v373);
																																			v394 = lda_u32_o(add64(v392, splat64(56u64 as u64)), v373);
																																			v396 = ceq_r(v394, splat(0u32 as u32));
																																			v397 = bic_r(v373, v396);
																																			v398 = any(&v397);
																																			if v398 {
																																				'b80: {
																																					v404 = lda_u64(v80, v397);
																																					v406 = lda_u32_o(add64(v404, splat64(64u64 as u64)), v397);
																																					v407 = lda_u64(v84, v397);
																																					v411 = ceq_r(v406, (lo::<1, 2>(shr64(v407, (32u64 as u32) % 64))));
																																					v412 = and_r(v397, v411);
																																					v413 = bic_r(v397, v411);
																																					v414 = any(&v412);
																																					if v414 {
																																						v421 = lda_u64(add64(a0, splat64(72u64 as u64)), v412);
																																						v422 = lda_u64(v80, v412);
																																						v424 = lda_u32_o(add64(v422, splat64(68u64 as u64)), v412);
																																						v426 = sub64(v421, cat_w(v424, R([vdupq_n_u32(0); 1])));
																																						v429 = v426;
																																						break 'b80;
																																					} else {
																																						v429 = splat64(v29 as u64);
																																						break 'b80;
																																					}
																																				}
																																				'b85: {
																																					v430 = any(&v413);
																																					if v430 {
																																						'b88: {
																																							v432 = lda_u64(v80, v413);
																																							v434 = lda_u32_o(add64(v432, splat64(64u64 as u64)), v413);
																																							v436 = ceq_r(v434, splat(0u32 as u32));
																																							v437 = bic_r(v413, v436);
																																							v438 = any(&v437);
																																							if v438 {
																																								'b89: {
																																									v444 = lda_u64(v80, v437);
																																									v446 = lda_u32_o(add64(v444, splat64(72u64 as u64)), v437);
																																									v447 = lda_u64(v84, v437);
																																									v451 = ceq_r(v446, (lo::<1, 2>(shr64(v447, (32u64 as u32) % 64))));
																																									v452 = and_r(v437, v451);
																																									v453 = bic_r(v437, v451);
																																									v454 = any(&v452);
																																									if v454 {
																																										v461 = lda_u64(add64(a0, splat64(80u64 as u64)), v452);
																																										v462 = lda_u64(v80, v452);
																																										v464 = lda_u32_o(add64(v462, splat64(76u64 as u64)), v452);
																																										v466 = sub64(v461, cat_w(v464, R([vdupq_n_u32(0); 1])));
																																										v469 = v466;
																																										break 'b89;
																																									} else {
																																										v469 = splat64(v29 as u64);
																																										break 'b89;
																																									}
																																								}
																																								'b94: {
																																									v470 = any(&v453);
																																									if v470 {
																																										'b97: {
																																											v472 = lda_u64(v80, v453);
																																											v474 = lda_u32_o(add64(v472, splat64(72u64 as u64)), v453);
																																											v476 = ceq_r(v474, splat(0u32 as u32));
																																											v477 = bic_r(v453, v476);
																																											v478 = any(&v477);
																																											if v478 {
																																												'b98: {
																																													v484 = lda_u64(v80, v477);
																																													v486 = lda_u32_o(add64(v484, splat64(80u64 as u64)), v477);
																																													v487 = lda_u64(v84, v477);
																																													v491 = ceq_r(v486, (lo::<1, 2>(shr64(v487, (32u64 as u32) % 64))));
																																													v492 = and_r(v477, v491);
																																													v493 = bic_r(v477, v491);
																																													v494 = any(&v492);
																																													if v494 {
																																														v501 = lda_u64(add64(a0, splat64(88u64 as u64)), v492);
																																														v502 = lda_u64(v80, v492);
																																														v504 = lda_u32_o(add64(v502, splat64(84u64 as u64)), v492);
																																														v506 = sub64(v501, cat_w(v504, R([vdupq_n_u32(0); 1])));
																																														v509 = v506;
																																														break 'b98;
																																													} else {
																																														v509 = splat64(v29 as u64);
																																														break 'b98;
																																													}
																																												}
																																												'b103: {
																																													v510 = any(&v493);
																																													if v510 {
																																														'b106: {
																																															v512 = lda_u64(v80, v493);
																																															v514 = lda_u32_o(add64(v512, splat64(80u64 as u64)), v493);
																																															v516 = ceq_r(v514, splat(0u32 as u32));
																																															v517 = bic_r(v493, v516);
																																															v518 = any(&v517);
																																															if v518 {
																																																'b107: {
																																																	v524 = lda_u64(v80, v517);
																																																	v526 = lda_u32_o(add64(v524, splat64(88u64 as u64)), v517);
																																																	v527 = lda_u64(v84, v517);
																																																	v531 = ceq_r(v526, (lo::<1, 2>(shr64(v527, (32u64 as u32) % 64))));
																																																	v532 = and_r(v517, v531);
																																																	v533 = bic_r(v517, v531);
																																																	v534 = any(&v532);
																																																	if v534 {
																																																		v541 = lda_u64(add64(a0, splat64(96u64 as u64)), v532);
																																																		v542 = lda_u64(v80, v532);
																																																		v544 = lda_u32_o(add64(v542, splat64(92u64 as u64)), v532);
																																																		v546 = sub64(v541, cat_w(v544, R([vdupq_n_u32(0); 1])));
																																																		v549 = v546;
																																																		break 'b107;
																																																	} else {
																																																		v549 = splat64(v29 as u64);
																																																		break 'b107;
																																																	}
																																																}
																																																'b112: {
																																																	v550 = any(&v533);
																																																	if v550 {
																																																		'b115: {
																																																			v552 = lda_u64(v80, v533);
																																																			v554 = lda_u32_o(add64(v552, splat64(88u64 as u64)), v533);
																																																			v556 = ceq_r(v554, splat(0u32 as u32));
																																																			v557 = bic_r(v533, v556);
																																																			v558 = any(&v557);
																																																			if v558 {
																																																				'b116: {
																																																					v564 = lda_u64(v80, v557);
																																																					v566 = lda_u32_o(add64(v564, splat64(96u64 as u64)), v557);
																																																					v567 = lda_u64(v84, v557);
																																																					v571 = ceq_r(v566, (lo::<1, 2>(shr64(v567, (32u64 as u32) % 64))));
																																																					v572 = and_r(v557, v571);
																																																					v573 = bic_r(v557, v571);
																																																					v574 = any(&v572);
																																																					if v574 {
																																																						v581 = lda_u64(add64(a0, splat64(104u64 as u64)), v572);
																																																						v582 = lda_u64(v80, v572);
																																																						v584 = lda_u32_o(add64(v582, splat64(100u64 as u64)), v572);
																																																						v586 = sub64(v581, cat_w(v584, R([vdupq_n_u32(0); 1])));
																																																						v589 = v586;
																																																						break 'b116;
																																																					} else {
																																																						v589 = splat64(v29 as u64);
																																																						break 'b116;
																																																					}
																																																				}
																																																				'b121: {
																																																					v590 = any(&v573);
																																																					if v590 {
																																																						'b124: {
																																																							v592 = lda_u64(v80, v573);
																																																							v594 = lda_u32_o(add64(v592, splat64(96u64 as u64)), v573);
																																																							v596 = ceq_r(v594, splat(0u32 as u32));
																																																							v597 = bic_r(v573, v596);
																																																							v598 = any(&v597);
																																																							if v598 {
																																																								'b125: {
																																																									v604 = lda_u64(v80, v597);
																																																									v606 = lda_u32_o(add64(v604, splat64(104u64 as u64)), v597);
																																																									v607 = lda_u64(v84, v597);
																																																									v611 = ceq_r(v606, (lo::<1, 2>(shr64(v607, (32u64 as u32) % 64))));
																																																									v612 = and_r(v597, v611);
																																																									v613 = bic_r(v597, v611);
																																																									v614 = any(&v612);
																																																									if v614 {
																																																										v621 = lda_u64(add64(a0, splat64(112u64 as u64)), v612);
																																																										v622 = lda_u64(v80, v612);
																																																										v624 = lda_u32_o(add64(v622, splat64(108u64 as u64)), v612);
																																																										v626 = sub64(v621, cat_w(v624, R([vdupq_n_u32(0); 1])));
																																																										v629 = v626;
																																																										break 'b125;
																																																									} else {
																																																										v629 = splat64(v29 as u64);
																																																										break 'b125;
																																																									}
																																																								}
																																																								'b130: {
																																																									v630 = any(&v613);
																																																									if v630 {
																																																										'b133: {
																																																											v632 = lda_u64(v80, v613);
																																																											v634 = lda_u32_o(add64(v632, splat64(104u64 as u64)), v613);
																																																											v636 = ceq_r(v634, splat(0u32 as u32));
																																																											v637 = bic_r(v613, v636);
																																																											v638 = any(&v637);
																																																											if v638 {
																																																												'b134: {
																																																													v644 = lda_u64(v80, v637);
																																																													v646 = lda_u32_o(add64(v644, splat64(112u64 as u64)), v637);
																																																													v647 = lda_u64(v84, v637);
																																																													v651 = ceq_r(v646, (lo::<1, 2>(shr64(v647, (32u64 as u32) % 64))));
																																																													v652 = and_r(v637, v651);
																																																													v653 = bic_r(v637, v651);
																																																													v654 = any(&v652);
																																																													if v654 {
																																																														v661 = lda_u64(add64(a0, splat64(120u64 as u64)), v652);
																																																														v662 = lda_u64(v80, v652);
																																																														v664 = lda_u32_o(add64(v662, splat64(116u64 as u64)), v652);
																																																														v666 = sub64(v661, cat_w(v664, R([vdupq_n_u32(0); 1])));
																																																														v669 = v666;
																																																														break 'b134;
																																																													} else {
																																																														v669 = splat64(v29 as u64);
																																																														break 'b134;
																																																													}
																																																												}
																																																												'b139: {
																																																													v670 = any(&v653);
																																																													if v670 {
																																																														'b142: {
																																																															v672 = lda_u64(v80, v653);
																																																															v674 = lda_u32_o(add64(v672, splat64(112u64 as u64)), v653);
																																																															v676 = ceq_r(v674, splat(0u32 as u32));
																																																															v677 = bic_r(v653, v676);
																																																															v678 = any(&v677);
																																																															if v678 {
																																																																'b143: {
																																																																	v684 = lda_u64(v80, v677);
																																																																	v686 = lda_u32_o(add64(v684, splat64(120u64 as u64)), v677);
																																																																	v687 = lda_u64(v84, v677);
																																																																	v691 = ceq_r(v686, (lo::<1, 2>(shr64(v687, (32u64 as u32) % 64))));
																																																																	v692 = and_r(v677, v691);
																																																																	v693 = bic_r(v677, v691);
																																																																	v694 = any(&v692);
																																																																	if v694 {
																																																																		v701 = lda_u64(add64(a0, splat64(128u64 as u64)), v692);
																																																																		v702 = lda_u64(v80, v692);
																																																																		v704 = lda_u32_o(add64(v702, splat64(124u64 as u64)), v692);
																																																																		v706 = sub64(v701, cat_w(v704, R([vdupq_n_u32(0); 1])));
																																																																		v709 = v706;
																																																																		break 'b143;
																																																																	} else {
																																																																		v709 = splat64(v29 as u64);
																																																																		break 'b143;
																																																																	}
																																																																}
																																																																'b148: {
																																																																	v710 = any(&v693);
																																																																	if v710 {
																																																																		'b151: {
																																																																			v712 = lda_u64(v80, v693);
																																																																			v714 = lda_u32_o(add64(v712, splat64(120u64 as u64)), v693);
																																																																			v716 = ceq_r(v714, splat(0u32 as u32));
																																																																			v717 = bic_r(v693, v716);
																																																																			v718 = any(&v717);
																																																																			if v718 {
																																																																				'b152: {
																																																																					v724 = lda_u64(v80, v717);
																																																																					v726 = lda_u32_o(add64(v724, splat64(128u64 as u64)), v717);
																																																																					v727 = lda_u64(v84, v717);
																																																																					v731 = ceq_r(v726, (lo::<1, 2>(shr64(v727, (32u64 as u32) % 64))));
																																																																					v732 = and_r(v717, v731);
																																																																					v733 = bic_r(v717, v731);
																																																																					v734 = any(&v732);
																																																																					if v734 {
																																																																						v741 = lda_u64(add64(a0, splat64(136u64 as u64)), v732);
																																																																						v742 = lda_u64(v80, v732);
																																																																						v744 = lda_u32_o(add64(v742, splat64(132u64 as u64)), v732);
																																																																						v746 = sub64(v741, cat_w(v744, R([vdupq_n_u32(0); 1])));
																																																																						v749 = v746;
																																																																						break 'b152;
																																																																					} else {
																																																																						v749 = splat64(v29 as u64);
																																																																						break 'b152;
																																																																					}
																																																																				}
																																																																				'b157: {
																																																																					v750 = any(&v733);
																																																																					if v750 {
																																																																						'b160: {
																																																																							v752 = lda_u64(v80, v733);
																																																																							v754 = lda_u32_o(add64(v752, splat64(128u64 as u64)), v733);
																																																																							v756 = ceq_r(v754, splat(0u32 as u32));
																																																																							v757 = bic_r(v733, v756);
																																																																							v758 = any(&v757);
																																																																							if v758 {
																																																																								'b161: {
																																																																									v764 = lda_u64(v80, v757);
																																																																									v766 = lda_u32_o(add64(v764, splat64(136u64 as u64)), v757);
																																																																									v767 = lda_u64(v84, v757);
																																																																									v771 = ceq_r(v766, (lo::<1, 2>(shr64(v767, (32u64 as u32) % 64))));
																																																																									v772 = and_r(v757, v771);
																																																																									v773 = bic_r(v757, v771);
																																																																									v774 = any(&v772);
																																																																									if v774 {
																																																																										v781 = lda_u64(add64(a0, splat64(144u64 as u64)), v772);
																																																																										v782 = lda_u64(v80, v772);
																																																																										v784 = lda_u32_o(add64(v782, splat64(140u64 as u64)), v772);
																																																																										v786 = sub64(v781, cat_w(v784, R([vdupq_n_u32(0); 1])));
																																																																										v789 = v786;
																																																																										break 'b161;
																																																																									} else {
																																																																										v789 = splat64(v29 as u64);
																																																																										break 'b161;
																																																																									}
																																																																								}
																																																																								'b166: {
																																																																									v790 = any(&v773);
																																																																									if v790 {
																																																																										'b169: {
																																																																											v792 = lda_u64(v80, v773);
																																																																											v794 = lda_u32_o(add64(v792, splat64(136u64 as u64)), v773);
																																																																											v796 = ceq_r(v794, splat(0u32 as u32));
																																																																											v797 = bic_r(v773, v796);
																																																																											v798 = any(&v797);
																																																																											if v798 {
																																																																												'b170: {
																																																																													v804 = lda_u64(v80, v797);
																																																																													v806 = lda_u32_o(add64(v804, splat64(144u64 as u64)), v797);
																																																																													v807 = lda_u64(v84, v797);
																																																																													v811 = ceq_r(v806, (lo::<1, 2>(shr64(v807, (32u64 as u32) % 64))));
																																																																													v812 = and_r(v797, v811);
																																																																													v813 = bic_r(v797, v811);
																																																																													v814 = any(&v812);
																																																																													if v814 {
																																																																														v821 = lda_u64(add64(a0, splat64(152u64 as u64)), v812);
																																																																														v822 = lda_u64(v80, v812);
																																																																														v824 = lda_u32_o(add64(v822, splat64(148u64 as u64)), v812);
																																																																														v826 = sub64(v821, cat_w(v824, R([vdupq_n_u32(0); 1])));
																																																																														v829 = v826;
																																																																														break 'b170;
																																																																													} else {
																																																																														v829 = splat64(v29 as u64);
																																																																														break 'b170;
																																																																													}
																																																																												}
																																																																												'b175: {
																																																																													v830 = any(&v813);
																																																																													if v830 {
																																																																														'b178: {
																																																																															v832 = lda_u64(v80, v813);
																																																																															v834 = lda_u32_o(add64(v832, splat64(144u64 as u64)), v813);
																																																																															v836 = ceq_r(v834, splat(0u32 as u32));
																																																																															v837 = bic_r(v813, v836);
																																																																															v838 = any(&v837);
																																																																															if v838 {
																																																																																'b179: {
																																																																																	v844 = lda_u64(v80, v837);
																																																																																	v846 = lda_u32_o(add64(v844, splat64(152u64 as u64)), v837);
																																																																																	v847 = lda_u64(v84, v837);
																																																																																	v851 = ceq_r(v846, (lo::<1, 2>(shr64(v847, (32u64 as u32) % 64))));
																																																																																	v852 = and_r(v837, v851);
																																																																																	v853 = bic_r(v837, v851);
																																																																																	v854 = any(&v852);
																																																																																	if v854 {
																																																																																		v861 = lda_u64(add64(a0, splat64(160u64 as u64)), v852);
																																																																																		v862 = lda_u64(v80, v852);
																																																																																		v864 = lda_u32_o(add64(v862, splat64(156u64 as u64)), v852);
																																																																																		v866 = sub64(v861, cat_w(v864, R([vdupq_n_u32(0); 1])));
																																																																																		v869 = v866;
																																																																																		break 'b179;
																																																																																	} else {
																																																																																		v869 = splat64(v29 as u64);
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
			v76 = i328004bd387bf448(cx, fp.wrapping_add(0), v24, v51);
			v78 = splat64(v76 as u64);
			break 'b5;
		}
	}
	return v78;
}

/// `wv_present`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc78999a18902045(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v112: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v166: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = iee41723c097d34b5(cx, fp.wrapping_add(14848), v3, a0, a1, a3, a5, a6, v48);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, 0u32);
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(splat(v83 as u32), v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((fp as u64).wrapping_add(9728), 128);
							v104 = ((v83 as u64)).wrapping_mul(8u64);
							v105 = add64(v102, splat64(v104 as u64));
							v106 = ie9454eae78fe1431(cx, fp.wrapping_add(14848), v98, a0, a1, a3, a5, a6, v83);
							stj_u64(v98, v106, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v104 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v112 = v83.wrapping_add(1u32);
								(v82, v83) = (v108, v112);
								continue 'l16;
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
				v86 = fla((fp as u64).wrapping_add(9728), 128);
				v87 = i3ab7fac0e0381775(cx, fp.wrapping_add(14848), v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v86, v48);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v117 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v118 = and_r(v93, v117);
					v120 = bsl_r(v118, ceq_r(v80, R([vdupq_n_u32(0); 1])), v91);
					v121 = orr_r(v92, v118);
					v122 = bic_r(v93, v121);
					v123 = any(&v122);
					if v123 {
						'b30: {
							v127 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v128 = a7;
							v129 = and_r(v122, v128);
							v130 = any(&v129);
							if v130 {
								v134 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v137 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v129, v134), 1);
								v139 = bsl_r(v129, cge_r(v127, v137), a7);
								v142 = v139;
								break 'b30;
							} else {
								v142 = a7;
								break 'b30;
							}
						}
						'b33: {
							v143 = v142;
							v144 = and_r(v122, v143);
							v145 = any(&v144);
							if v145 {
								v149 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v152 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v144, v149), 1);
								v154 = bsl_r(v144, clt_r(v127, v152), v142);
								v157 = v154;
								break 'b33;
							} else {
								v157 = v142;
								break 'b33;
							}
						}
						'b38: {
							v158 = v157;
							v159 = and_r(v122, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v162 = (v29 == 2u32);
									if v162 {
										v169 = bsl_r(v159, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
										v172 = v169;
										break 'b39;
									} else {
										v172 = splat(if v162 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v174 = and_r(v172, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v175 = v174;
									v176 = bic_r(v159, v175);
									v177 = any(&v176);
									if v177 {
										v179 = add_r(splat(v40 as u32), a4);
										v183 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v38 as u64))) as *const u32, v179.0[r], v176.0[r])));
										v184 = i0e7f2b95da9d3bd5(cx, fp.wrapping_add(23040), v176, a0, v183);
										v186 = lda_u64_o(add64(v184, splat64(600u64 as u64)), v176);
										v192 = lda_u32_o(add64(v184, add64(v186, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 1])))), v176);
										v194 = bsl_r(v176, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
										v197 = v194;
										break 'b42;
									} else {
										v197 = v174;
										break 'b42;
									}
								}
								v198 = bsl_r(v159, v197, v157);
								v165 = v198;
								break 'b38;
							} else {
								v165 = v157;
								break 'b38;
							}
						}
						v166 = bsl_r(v122, v165, v120);
						v69 = v166;
						break 'b11;
					} else {
						v69 = v120;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc8b650e68da7b82(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(14336);
	i83b2c977c46472b0(cx, fp.wrapping_add(26624), v3, a0, a1, a2, true);
	v15 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = ifb8ac3a607b61b54(cx, fp.wrapping_add(26624), v3, a0, v24);
	v26 = (fp as u64).wrapping_add(23296);
	ib6f89b729b1e0310(cx, fp.wrapping_add(26624), v3, v25, v21);
	v28 = (fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = ifb8ac3a607b61b54(cx, fp.wrapping_add(26624), v3, a0, v31);
	v33 = i7f77bdf4831f0f9b(cx, fp.wrapping_add(26624), v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = ifb8ac3a607b61b54(cx, fp.wrapping_add(26624), v3, a0, v35);
	v38 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v40 = i4b71e1bf758964bb(cx, fp.wrapping_add(26624), v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcbdcb8a49543dcd(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	iaa80fbb2e8e43006(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcbdea21104895ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v122: u64;
	let mut v131: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v230: bool;
	let mut v139: u32;
	let mut v232: i64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: i64;
	let mut v179: u32;
	let mut v236: u32;
	let mut v158: u64;
	let mut v159: i64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u8;
	let mut v187: u64;
	let mut v238: u64;
	let mut v254: R<1>;
	let mut v255: u32;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v246: u32;
	let mut v256: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v169: u32;
	let mut v273: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v309: R<1>;
	let mut v296: u32;
	let mut v281: i64;
	let mut v312: bool;
	let mut v287: bool;
	let mut v315: i64;
	let mut v290: i64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u8;
	let mut v326: u64;
	let mut v334: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = ie2749d765c2f2cc3(cx, fp.wrapping_add(4096), v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<1, 2>(shr64(v40, (56u64 as u32) % 64));
		v44 = orr_r(shl64(v40, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v46, v47, v48) = (v11, v44, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v49 = any(&v46);
				if v49 {
					v64 = eq64(and_r(v47, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v65 = and_r(v46, v64);
					v66 = any(&v65);
					if v66 {
						v70 = bsl_w(v65, shl64(v47, (1u64 as u32) % 64), v47);
						v72 = bsl_r(v65, add_r(v48, splat(1u32 as u32)), v48);
						(v46, v47, v48) = (v65, v70, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v51 = add_r(v48, splat(1u32 as u32));
				v52 = a0.wrapping_add(80u64);
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words1(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v80 == 3u64)) {
					v83 = a0.wrapping_add(51536u64);
					v84 = mul_r(v42, splat(32u32 as u32));
					v86 = clt_r(v51, splat(32u32 as u32));
					v87 = bic_r(v11, v86);
					v90 = sub_r(add_r(v84, bsl_r(v87, splat(32u32 as u32), v51)), splat(1u32 as u32));
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v83 as u64))) as *const u32, v90.0[r], v11.0[r])));
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (add_r(v95, splat(v94 as u32)), v90, v11); for r in 0..1 { scatter_u32((0u64.wrapping_add((v83 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			ib0838f09b007fef6(cx, fp.wrapping_add(3072), v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = i6b8a49bceacbd27a(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
				v109 = v108;
				v110 = and_r(v11, v109);
				v111 = bic_r(v11, v110);
				v112 = any(&v111);
				if v112 {
					'b28: {
						v117 = (a0 as i64);
						if v112 {
							v120 = 0u32;
							'l27: loop {
								v122 = ((v117 as u64)).wrapping_add(51536u64);
								(((v122.wrapping_add((((v120 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v112 {
									v131 = v120.wrapping_add(1u32);
									if v112 {
										if ((v131 < 8192u32)) {
											v120 = v131;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v112 {
							v150 = a0.wrapping_add(48u64);
							v151 = (((v150 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v151)) {
								v139 = 0u32;
								'l47: loop {
									'b62: {
										v140 = a0.wrapping_add(18768u64);
										v143 = v140.wrapping_add((((v139 as u64)).wrapping_mul(16u64)));
										v144 = v143.wrapping_add(0u64);
										v145 = (((v144 as u64)) as *const i64).read_unaligned();
										if ((v145 != (-1i64 as i64))) {
											v158 = v143.wrapping_add(8u64);
											v159 = (((v158 as u64)) as *const i64).read_unaligned();
											if ((v159 > (0i64 as i64))) {
												v163 = (((v144 as u64)) as *const i64).read_unaligned();
												v164 = (((v158 as u64)) as *const i64).read_unaligned();
												ie0afb627f07abd9b(cx, fp.wrapping_add(3072), v111, a0, v163, ((v164 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v112 {
										v169 = v139.wrapping_add(1u32);
										if v112 {
											v172 = (v169 as u64);
											v173 = (((v150 as u64)) as *const u64).read_unaligned();
											if ((v172 < v173)) {
												v139 = v169;
												continue 'l47;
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
					'b56: {
						id503833b876ec25e(cx, fp.wrapping_add(3072), v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = i674b0cbf98a31d8b(cx, fp.wrapping_add(4096), v111, v180, v179);
								(((v183 as u64)) as *mut u8).write_unaligned(v184);
								if v112 {
									v195 = v179.wrapping_add(1u32);
									if v112 {
										if ((v195 < 256u32)) {
											v179 = v195;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					v187 = (v117 as u64);
					(((v187.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
					(((v187.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v114 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v114 == 1u64)) {
					v203 = i01e7495f626ac4a3(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
					v204 = v203;
					v205 = and_r(v11, v204);
					v206 = bic_r(v11, v205);
					v207 = any(&v206);
					if v207 {
						'b37: {
							v212 = ge64s(a1, splat64((0i64 as i64) as u64));
							v214 = and_r(v212, lt64(v37, splat64(4294967296u64 as u64)));
							v215 = v214;
							v216 = and_r(v206, v215);
							v218 = (((base_on(&v216, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v221 = and_r(v214, splat(if ((v218 < 1024u64)) { u32::MAX } else { 0 }));
							v222 = and_r(v206, v221);
							v223 = bic_r(v206, v221);
							v224 = any(&v222);
							if v224 {
								ia55b6633c41b03d4(cx, fp.wrapping_add(3072), v222, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v230 = any(&v223);
							if v230 {
								v232 = (a0 as i64);
								if v230 {
									v236 = 0u32;
									'l57: loop {
										v238 = ((v232 as u64)).wrapping_add(51536u64);
										(((v238.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v230 {
											v246 = v236.wrapping_add(1u32);
											if v230 {
												if ((v246 < 8192u32)) {
													v236 = v246;
													continue 'l57;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v207 {
								(v254, v255) = (v206, 0u32);
								'l67: loop {
									'b85: {
										v256 = a0.wrapping_add(2384u64);
										v260 = (((base_on(&v254, (v256.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v261 = (v260 as u64);
										if ((v261 == 0u64)) {
											break 'b85;
										} else {
											v273 = any(&v254);
											if v273 {
												'b99: {
													v275 = and_r(v254, v221);
													v276 = bic_r(v254, v221);
													v277 = any(&v275);
													if v277 {
														v281 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														ie9702f4178e61770(cx, fp.wrapping_add(3072), v275, a0, v281.wrapping_add(((v255 as i64))), v261);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v287 = any(&v276);
												if v287 {
													v290 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													ie0afb627f07abd9b(cx, fp.wrapping_add(3072), v276, a0, v290.wrapping_add(((v255 as i64))), v261);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v269 = bic_r(v254, v205);
									v270 = any(&v269);
									if v270 {
										v296 = v255.wrapping_add(1u32);
										if v270 {
											if ((v296 < 4096u32)) {
												(v254, v255) = (v269, v296);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v264 = bic_r(v206, v205);
						v265 = any(&v264);
						if v265 {
							'b96: {
								v304 = and_r(v264, v221);
								v305 = bic_r(v264, v221);
								v306 = any(&v304);
								if v306 {
									v309 = i6b8a49bceacbd27a(cx, fp.wrapping_add(3072), v304, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v312 = any(&v305);
							if v312 {
								'b109: {
									id503833b876ec25e(cx, fp.wrapping_add(3072), v305, a0, a1, a2);
									v315 = (a0 as i64);
									if v312 {
										v318 = 0u32;
										'l108: loop {
											v319 = (v315 as u64);
											v320 = v319.wrapping_add(80u64);
											v322 = v320.wrapping_add(((v318 as u64)));
											v323 = i674b0cbf98a31d8b(cx, fp.wrapping_add(4096), v305, v319, v318);
											(((v322 as u64)) as *mut u8).write_unaligned(v323);
											if v312 {
												v334 = v318.wrapping_add(1u32);
												if v312 {
													if ((v334 < 256u32)) {
														v318 = v334;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								v326 = (v315 as u64);
								(((v326.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
								(((v326.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v209 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((v209 == 0u64)) {
						v342 = i495b9d830f5acc4e(cx, fp.wrapping_add(3072), v11, a0, a1, v100);
						v344 = ceq_r(v342, R([vdupq_n_u32(0); 1]));
						v345 = and_r(v11, v344);
						v346 = any(&v345);
						if v346 {
							if63460c8d1c4b847(cx, fp.wrapping_add(3072), v345, a0, a1, a2);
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
	}
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcdf69791c80b390(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: i64;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v164: u32;
	let mut v213: i64;
	let mut v214: u64;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: i64;
	let mut v223: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<1>;
	let mut v231: u32;
	let mut v237: u32;
	let mut v235: u32;
	let mut v240: u32;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<1>;
	let mut v257: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v264: R<1>;
	let mut v267: u64;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: R<1>;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = i27eeaca5c3c708df(cx, fp.wrapping_add(4608), v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = (((v38 as u32)) & v44);
	(v48, v49, v50, v51) = (v18, splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v48); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v58); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = if04333322ba0243f(cx, fp.wrapping_add(4608), v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v104 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v96)[last(&v18)] as u32));
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = ib5053ce2072de78e(cx, fp.wrapping_add(4608), v110, a0, a1, v119);
											v147 = v136.wrapping_add((((((((((((((((v137 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v44)) as u64)).wrapping_mul(4u64)));
											v149 = { let a = [(v147 as u64); 16]; let xs = words1(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 16]; let b = bits(&v110); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											(((a0.wrapping_add(((v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v149)[last(&v110)] as u32));
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = ib5053ce2072de78e(cx, fp.wrapping_add(4608), v18, a0, a1, v212);
										v214 = (v213 as u64);
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = (v214 as i64);
										v223 = (((v221 as u64)) ^ 9223372036854775808u64);
										if v220 {
											v231 = (v223 as u32);
											v237 = v231;
											break 'b44;
										} else {
											v235 = (((((v221 as i32)) as u32)) ^ 2147483648u32);
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = (v223.wrapping_shr(32u64 as u32) as u32);
											v243 = v240;
											break 'b47;
										} else {
											v243 = 0u32;
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v250 = clt_r(splat(v237 as u32), v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words1(splat(v237 as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = cgt_r(splat(v237 as u32), v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words1(splat(v237 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v270 = clt_r(splat(v243 as u32), v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words1(splat(v243 as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = cgt_r(splat(v243 as u32), v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words1(splat(v243 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 16]; let xs = words1(v206); let ys = [0; 16]; let b = bits(&v209); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = v38.wrapping_mul(((a2 as u64)));
				v302 = a0.wrapping_add(636u64);
				v303 = (v301 as u32);
				v304 = { let b = bits(&v18); let x = (v303 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v302 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v307 = clt_r(add_r(v304, splat(v303 as u32)), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 16]; let xs = words1(add_r(splat(((v301.wrapping_shr(32u64 as u32) as u32)) as u32), v309)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcfaf957beaa2eb9(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i1b8c9b7e9c2bf7ad(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

