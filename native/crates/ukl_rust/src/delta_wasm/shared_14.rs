//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `delta_work`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i28bff93f3d188b52(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v24: R<2>;
	let mut v29: u64;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: bool;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v117: R<4>;
	let mut v122: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v138: R<4>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<4>;
	let mut v162: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v178: R<4>;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v201: R<4>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<4>;
	let mut v202: R<4>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v224: R<2>;
	let mut v226: R<4>;
	let mut v229: R<4>;
	let mut v218: R<4>;
	let mut v230: bool;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<4>;
	let mut v242: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v269: R<4>;
	let mut v258: R<4>;
	let mut v270: bool;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<4>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<4>;
	let mut v282: R<4>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v304: R<2>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v298: R<4>;
	let mut v310: bool;
	let mut v312: R<4>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<4>;
	let mut v324: R<4>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v337: R<4>;
	let mut v322: R<4>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v349: R<4>;
	let mut v338: R<4>;
	let mut v350: bool;
	let mut v352: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v361: R<4>;
	let mut v364: R<4>;
	let mut v366: R<2>;
	let mut v367: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v377: R<4>;
	let mut v362: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v384: R<2>;
	let mut v386: R<4>;
	let mut v389: R<4>;
	let mut v378: R<4>;
	let mut v390: bool;
	let mut v392: R<4>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<4>;
	let mut v404: R<4>;
	let mut v406: R<2>;
	let mut v407: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v417: R<4>;
	let mut v402: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v429: R<4>;
	let mut v418: R<4>;
	let mut v430: bool;
	let mut v432: R<4>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v441: R<4>;
	let mut v444: R<4>;
	let mut v446: R<2>;
	let mut v447: R<4>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<4>;
	let mut v442: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v464: R<2>;
	let mut v466: R<4>;
	let mut v469: R<4>;
	let mut v458: R<4>;
	let mut v470: bool;
	let mut v472: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v481: R<4>;
	let mut v484: R<4>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v497: R<4>;
	let mut v482: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v506: R<4>;
	let mut v509: R<4>;
	let mut v498: R<4>;
	let mut v510: bool;
	let mut v512: R<4>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: R<4>;
	let mut v524: R<4>;
	let mut v526: R<2>;
	let mut v527: R<4>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v537: R<4>;
	let mut v522: R<4>;
	let mut v541: R<4>;
	let mut v542: R<4>;
	let mut v544: R<2>;
	let mut v546: R<4>;
	let mut v549: R<4>;
	let mut v538: R<4>;
	let mut v550: bool;
	let mut v552: R<4>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v561: R<4>;
	let mut v564: R<4>;
	let mut v566: R<2>;
	let mut v567: R<4>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v577: R<4>;
	let mut v562: R<4>;
	let mut v581: R<4>;
	let mut v582: R<4>;
	let mut v584: R<2>;
	let mut v586: R<4>;
	let mut v589: R<4>;
	let mut v578: R<4>;
	let mut v590: bool;
	let mut v592: R<4>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v601: R<4>;
	let mut v604: R<4>;
	let mut v606: R<2>;
	let mut v607: R<4>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v617: R<4>;
	let mut v602: R<4>;
	let mut v621: R<4>;
	let mut v622: R<4>;
	let mut v624: R<2>;
	let mut v626: R<4>;
	let mut v629: R<4>;
	let mut v618: R<4>;
	let mut v630: bool;
	let mut v632: R<4>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v641: R<4>;
	let mut v644: R<4>;
	let mut v646: R<2>;
	let mut v647: R<4>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v657: R<4>;
	let mut v642: R<4>;
	let mut v661: R<4>;
	let mut v662: R<4>;
	let mut v664: R<2>;
	let mut v666: R<4>;
	let mut v669: R<4>;
	let mut v658: R<4>;
	let mut v670: bool;
	let mut v672: R<4>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v681: R<4>;
	let mut v684: R<4>;
	let mut v686: R<2>;
	let mut v687: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v697: R<4>;
	let mut v682: R<4>;
	let mut v701: R<4>;
	let mut v702: R<4>;
	let mut v704: R<2>;
	let mut v706: R<4>;
	let mut v709: R<4>;
	let mut v698: R<4>;
	let mut v710: bool;
	let mut v712: R<4>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v721: R<4>;
	let mut v724: R<4>;
	let mut v726: R<2>;
	let mut v727: R<4>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v737: R<4>;
	let mut v722: R<4>;
	let mut v741: R<4>;
	let mut v742: R<4>;
	let mut v744: R<2>;
	let mut v746: R<4>;
	let mut v749: R<4>;
	let mut v738: R<4>;
	let mut v750: bool;
	let mut v752: R<4>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: bool;
	let mut v761: R<4>;
	let mut v764: R<4>;
	let mut v766: R<2>;
	let mut v767: R<4>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v777: R<4>;
	let mut v762: R<4>;
	let mut v781: R<4>;
	let mut v782: R<4>;
	let mut v784: R<2>;
	let mut v786: R<4>;
	let mut v789: R<4>;
	let mut v778: R<4>;
	let mut v790: bool;
	let mut v792: R<4>;
	let mut v794: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v801: R<4>;
	let mut v804: R<4>;
	let mut v806: R<2>;
	let mut v807: R<4>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v817: R<4>;
	let mut v802: R<4>;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v824: R<2>;
	let mut v826: R<4>;
	let mut v829: R<4>;
	let mut v818: R<4>;
	let mut v830: bool;
	let mut v832: R<4>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v841: R<4>;
	let mut v844: R<4>;
	let mut v846: R<2>;
	let mut v847: R<4>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v857: R<4>;
	let mut v842: R<4>;
	let mut v861: R<4>;
	let mut v862: R<4>;
	let mut v864: R<2>;
	let mut v866: R<4>;
	let mut v869: R<4>;
	let mut v858: R<4>;
	let mut v870: bool;
	let mut v872: R<4>;
	let mut v875: R<4>;
	let mut v876: R<4>;
	'b5: {
		v24 = k;
		v29 = 0u64;
		v51 = (l64(a0)[first(&v24) & 7] as u64);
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
					v89 = ceq_r(v83, (lo::<2, 4>(shr64(v85, (32u64 as u32) % 64))));
					v90 = and_r(v73, v89);
					v91 = bic_r(v73, v89);
					v92 = any(&v90);
					if v92 {
						v96 = lda_u64(add64(a0, splat64(8u64 as u64)), v90);
						v97 = lda_u64(v80, v90);
						v99 = lda_u32_o(add64(v97, splat64(4u64 as u64)), v90);
						v101 = sub64(v96, cat_w(v99, R([vdupq_n_u32(0); 2])));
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
									v131 = ceq_r(v126, (lo::<2, 4>(shr64(v127, (32u64 as u32) % 64))));
									v132 = and_r(v112, v131);
									v133 = bic_r(v112, v131);
									v134 = any(&v132);
									if v134 {
										v141 = lda_u64(add64(a0, splat64(16u64 as u64)), v132);
										v142 = lda_u64(v80, v132);
										v144 = lda_u32_o(add64(v142, splat64(12u64 as u64)), v132);
										v146 = sub64(v141, cat_w(v144, R([vdupq_n_u32(0); 2])));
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
													v171 = ceq_r(v166, (lo::<2, 4>(shr64(v167, (32u64 as u32) % 64))));
													v172 = and_r(v157, v171);
													v173 = bic_r(v157, v171);
													v174 = any(&v172);
													if v174 {
														v181 = lda_u64(add64(a0, splat64(24u64 as u64)), v172);
														v182 = lda_u64(v80, v172);
														v184 = lda_u32_o(add64(v182, splat64(20u64 as u64)), v172);
														v186 = sub64(v181, cat_w(v184, R([vdupq_n_u32(0); 2])));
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
																	v211 = ceq_r(v206, (lo::<2, 4>(shr64(v207, (32u64 as u32) % 64))));
																	v212 = and_r(v197, v211);
																	v213 = bic_r(v197, v211);
																	v214 = any(&v212);
																	if v214 {
																		v221 = lda_u64(add64(a0, splat64(32u64 as u64)), v212);
																		v222 = lda_u64(v80, v212);
																		v224 = lda_u32_o(add64(v222, splat64(28u64 as u64)), v212);
																		v226 = sub64(v221, cat_w(v224, R([vdupq_n_u32(0); 2])));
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
																					v251 = ceq_r(v246, (lo::<2, 4>(shr64(v247, (32u64 as u32) % 64))));
																					v252 = and_r(v237, v251);
																					v253 = bic_r(v237, v251);
																					v254 = any(&v252);
																					if v254 {
																						v261 = lda_u64(add64(a0, splat64(40u64 as u64)), v252);
																						v262 = lda_u64(v80, v252);
																						v264 = lda_u32_o(add64(v262, splat64(36u64 as u64)), v252);
																						v266 = sub64(v261, cat_w(v264, R([vdupq_n_u32(0); 2])));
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
																									v291 = ceq_r(v286, (lo::<2, 4>(shr64(v287, (32u64 as u32) % 64))));
																									v292 = and_r(v277, v291);
																									v293 = bic_r(v277, v291);
																									v294 = any(&v292);
																									if v294 {
																										v301 = lda_u64(add64(a0, splat64(48u64 as u64)), v292);
																										v302 = lda_u64(v80, v292);
																										v304 = lda_u32_o(add64(v302, splat64(44u64 as u64)), v292);
																										v306 = sub64(v301, cat_w(v304, R([vdupq_n_u32(0); 2])));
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
																													v331 = ceq_r(v326, (lo::<2, 4>(shr64(v327, (32u64 as u32) % 64))));
																													v332 = and_r(v317, v331);
																													v333 = bic_r(v317, v331);
																													v334 = any(&v332);
																													if v334 {
																														v341 = lda_u64(add64(a0, splat64(56u64 as u64)), v332);
																														v342 = lda_u64(v80, v332);
																														v344 = lda_u32_o(add64(v342, splat64(52u64 as u64)), v332);
																														v346 = sub64(v341, cat_w(v344, R([vdupq_n_u32(0); 2])));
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
																																	v371 = ceq_r(v366, (lo::<2, 4>(shr64(v367, (32u64 as u32) % 64))));
																																	v372 = and_r(v357, v371);
																																	v373 = bic_r(v357, v371);
																																	v374 = any(&v372);
																																	if v374 {
																																		v381 = lda_u64(add64(a0, splat64(64u64 as u64)), v372);
																																		v382 = lda_u64(v80, v372);
																																		v384 = lda_u32_o(add64(v382, splat64(60u64 as u64)), v372);
																																		v386 = sub64(v381, cat_w(v384, R([vdupq_n_u32(0); 2])));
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
																																					v411 = ceq_r(v406, (lo::<2, 4>(shr64(v407, (32u64 as u32) % 64))));
																																					v412 = and_r(v397, v411);
																																					v413 = bic_r(v397, v411);
																																					v414 = any(&v412);
																																					if v414 {
																																						v421 = lda_u64(add64(a0, splat64(72u64 as u64)), v412);
																																						v422 = lda_u64(v80, v412);
																																						v424 = lda_u32_o(add64(v422, splat64(68u64 as u64)), v412);
																																						v426 = sub64(v421, cat_w(v424, R([vdupq_n_u32(0); 2])));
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
																																									v451 = ceq_r(v446, (lo::<2, 4>(shr64(v447, (32u64 as u32) % 64))));
																																									v452 = and_r(v437, v451);
																																									v453 = bic_r(v437, v451);
																																									v454 = any(&v452);
																																									if v454 {
																																										v461 = lda_u64(add64(a0, splat64(80u64 as u64)), v452);
																																										v462 = lda_u64(v80, v452);
																																										v464 = lda_u32_o(add64(v462, splat64(76u64 as u64)), v452);
																																										v466 = sub64(v461, cat_w(v464, R([vdupq_n_u32(0); 2])));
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
																																													v491 = ceq_r(v486, (lo::<2, 4>(shr64(v487, (32u64 as u32) % 64))));
																																													v492 = and_r(v477, v491);
																																													v493 = bic_r(v477, v491);
																																													v494 = any(&v492);
																																													if v494 {
																																														v501 = lda_u64(add64(a0, splat64(88u64 as u64)), v492);
																																														v502 = lda_u64(v80, v492);
																																														v504 = lda_u32_o(add64(v502, splat64(84u64 as u64)), v492);
																																														v506 = sub64(v501, cat_w(v504, R([vdupq_n_u32(0); 2])));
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
																																																	v531 = ceq_r(v526, (lo::<2, 4>(shr64(v527, (32u64 as u32) % 64))));
																																																	v532 = and_r(v517, v531);
																																																	v533 = bic_r(v517, v531);
																																																	v534 = any(&v532);
																																																	if v534 {
																																																		v541 = lda_u64(add64(a0, splat64(96u64 as u64)), v532);
																																																		v542 = lda_u64(v80, v532);
																																																		v544 = lda_u32_o(add64(v542, splat64(92u64 as u64)), v532);
																																																		v546 = sub64(v541, cat_w(v544, R([vdupq_n_u32(0); 2])));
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
																																																					v571 = ceq_r(v566, (lo::<2, 4>(shr64(v567, (32u64 as u32) % 64))));
																																																					v572 = and_r(v557, v571);
																																																					v573 = bic_r(v557, v571);
																																																					v574 = any(&v572);
																																																					if v574 {
																																																						v581 = lda_u64(add64(a0, splat64(104u64 as u64)), v572);
																																																						v582 = lda_u64(v80, v572);
																																																						v584 = lda_u32_o(add64(v582, splat64(100u64 as u64)), v572);
																																																						v586 = sub64(v581, cat_w(v584, R([vdupq_n_u32(0); 2])));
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
																																																									v611 = ceq_r(v606, (lo::<2, 4>(shr64(v607, (32u64 as u32) % 64))));
																																																									v612 = and_r(v597, v611);
																																																									v613 = bic_r(v597, v611);
																																																									v614 = any(&v612);
																																																									if v614 {
																																																										v621 = lda_u64(add64(a0, splat64(112u64 as u64)), v612);
																																																										v622 = lda_u64(v80, v612);
																																																										v624 = lda_u32_o(add64(v622, splat64(108u64 as u64)), v612);
																																																										v626 = sub64(v621, cat_w(v624, R([vdupq_n_u32(0); 2])));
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
																																																													v651 = ceq_r(v646, (lo::<2, 4>(shr64(v647, (32u64 as u32) % 64))));
																																																													v652 = and_r(v637, v651);
																																																													v653 = bic_r(v637, v651);
																																																													v654 = any(&v652);
																																																													if v654 {
																																																														v661 = lda_u64(add64(a0, splat64(120u64 as u64)), v652);
																																																														v662 = lda_u64(v80, v652);
																																																														v664 = lda_u32_o(add64(v662, splat64(116u64 as u64)), v652);
																																																														v666 = sub64(v661, cat_w(v664, R([vdupq_n_u32(0); 2])));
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
																																																																	v691 = ceq_r(v686, (lo::<2, 4>(shr64(v687, (32u64 as u32) % 64))));
																																																																	v692 = and_r(v677, v691);
																																																																	v693 = bic_r(v677, v691);
																																																																	v694 = any(&v692);
																																																																	if v694 {
																																																																		v701 = lda_u64(add64(a0, splat64(128u64 as u64)), v692);
																																																																		v702 = lda_u64(v80, v692);
																																																																		v704 = lda_u32_o(add64(v702, splat64(124u64 as u64)), v692);
																																																																		v706 = sub64(v701, cat_w(v704, R([vdupq_n_u32(0); 2])));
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
																																																																					v731 = ceq_r(v726, (lo::<2, 4>(shr64(v727, (32u64 as u32) % 64))));
																																																																					v732 = and_r(v717, v731);
																																																																					v733 = bic_r(v717, v731);
																																																																					v734 = any(&v732);
																																																																					if v734 {
																																																																						v741 = lda_u64(add64(a0, splat64(136u64 as u64)), v732);
																																																																						v742 = lda_u64(v80, v732);
																																																																						v744 = lda_u32_o(add64(v742, splat64(132u64 as u64)), v732);
																																																																						v746 = sub64(v741, cat_w(v744, R([vdupq_n_u32(0); 2])));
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
																																																																									v771 = ceq_r(v766, (lo::<2, 4>(shr64(v767, (32u64 as u32) % 64))));
																																																																									v772 = and_r(v757, v771);
																																																																									v773 = bic_r(v757, v771);
																																																																									v774 = any(&v772);
																																																																									if v774 {
																																																																										v781 = lda_u64(add64(a0, splat64(144u64 as u64)), v772);
																																																																										v782 = lda_u64(v80, v772);
																																																																										v784 = lda_u32_o(add64(v782, splat64(140u64 as u64)), v772);
																																																																										v786 = sub64(v781, cat_w(v784, R([vdupq_n_u32(0); 2])));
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
																																																																													v811 = ceq_r(v806, (lo::<2, 4>(shr64(v807, (32u64 as u32) % 64))));
																																																																													v812 = and_r(v797, v811);
																																																																													v813 = bic_r(v797, v811);
																																																																													v814 = any(&v812);
																																																																													if v814 {
																																																																														v821 = lda_u64(add64(a0, splat64(152u64 as u64)), v812);
																																																																														v822 = lda_u64(v80, v812);
																																																																														v824 = lda_u32_o(add64(v822, splat64(148u64 as u64)), v812);
																																																																														v826 = sub64(v821, cat_w(v824, R([vdupq_n_u32(0); 2])));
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
																																																																																	v851 = ceq_r(v846, (lo::<2, 4>(shr64(v847, (32u64 as u32) % 64))));
																																																																																	v852 = and_r(v837, v851);
																																																																																	v853 = bic_r(v837, v851);
																																																																																	v854 = any(&v852);
																																																																																	if v854 {
																																																																																		v861 = lda_u64(add64(a0, splat64(160u64 as u64)), v852);
																																																																																		v862 = lda_u64(v80, v852);
																																																																																		v864 = lda_u32_o(add64(v862, splat64(156u64 as u64)), v852);
																																																																																		v866 = sub64(v861, cat_w(v864, R([vdupq_n_u32(0); 2])));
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
				v122 = bsl_w(v73, add64(add64(v116, cat_w((lo::<2, 4>(v117)), R([vdupq_n_u32(0); 2]))), splat64(320u64 as u64)), splat64(0u64 as u64));
				v78 = v122;
				break 'b5;
			} else {
				v78 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v76 = i4405edcdb8ec60ea(cx, fp.wrapping_add(0), v24, v51);
			v78 = splat64(v76 as u64);
			break 'b5;
		}
	}
	return v78;
}

/// `rr_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i28f0ce22c5a4b85b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i78c95caff4fc805d(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i84889dff9703e1c8(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ic7d4d71f547c2a8c(cx, fp.wrapping_add(1536), v43, a0, splat(a1 as u32), v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i29039a92689d6635(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<4>;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: u32;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: R<2>;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v269: R<2>;
	let mut v272: u32;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v314: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v317: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v333: u32;
	let mut v334: u64;
	let mut v335: u64;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v345: R<2>;
	v14 = k;
	v57 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(44032);
	ifda0216f638d56dc(cx, fp.wrapping_add(27136), v14, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v14) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = ic2c17aa8155b9af3(cx, fp.wrapping_add(27136), v14, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = ib9bd12cf59c960a7(cx, fp.wrapping_add(27136), v14, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v105 = v81.wrapping_add(24u64);
			v106 = (((v105 as u64)) as *const u32).read_unaligned();
			v107 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v14, v66, v106);
			v109 = (((v81.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v110 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v14, v66, v109);
			v112 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v113 = v84.wrapping_add(8u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v116 = (((v81.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v117 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v14, v66, v116);
			v118 = (fp as u64).wrapping_add(19712);
			v119 = (fp as u64).wrapping_add(30720);
			id5cf771a2a6cc491(cx, fp.wrapping_add(27136), v14, v81, v107, v110, 8u32, v112, v114, v117, v118.wrapping_sub(v119));
			v122 = fla((fp as u64).wrapping_add(19712), 56);
			v123 = (l64(v122)[first(&v14) & 7] as u64);
			core::ptr::copy((v123 as u64) as *const u8, (v118 as u64) as *mut u8, 56);
			v127 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v132 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v134 = cge_r(v127, splat(v132 as u32));
			v135 = and_r(v14, v134);
			v136 = bic_r(v14, v135);
			v137 = any(&v136);
			if v137 {
				v140 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v141 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v136, v66, v140);
				v143 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v136, v66, v143);
				v146 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v150 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v146 as u32), v127), splat(3u32 as u32))));
				v153 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v136, v150), 1);
				v154 = (((v84 as u64)) as *const u32).read_unaligned();
				v157 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v153.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(2u32 as u32));
				v158 = and_r(v136, v157);
				v159 = orr_r(v135, v158);
				v160 = bic_r(v136, v159);
				v161 = any(&v160);
				if v161 {
					v164 = v81.wrapping_add(20u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v160, v66, v165);
					v167 = (((v113 as u64)) as *const u32).read_unaligned();
					v168 = i260e54e11cf1beaa(cx, fp.wrapping_add(27136), v160, v141, v166, v144, v127, v154, 2u32, v167);
					v170 = ceq_r(v168, splat(4294967295u32 as u32));
					v171 = and_r(v160, v170);
					v172 = orr_r(v159, v171);
					v173 = bic_r(v160, v172);
					v174 = any(&v173);
					if v174 {
						'b16: {
							v177 = i12902d86011fb1f2(cx, fp.wrapping_add(27136), v173, v141, v144, v127, v154);
							v178 = v177;
							v179 = and_r(v173, v178);
							v180 = bic_r(v173, v178);
							v181 = any(&v179);
							if v181 {
								v185 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v186 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v179, v66, v185);
								v189 = v186;
								break 'b16;
							} else {
								v189 = v59;
								break 'b16;
							}
						}
						'b19: {
							v190 = any(&v180);
							if v190 {
								v193 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v194 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v180, v66, v193);
								v195 = bsl_w(v180, splat64(v194 as u64), splat64(v189 as u64));
								v198 = v195;
								break 'b19;
							} else {
								v198 = splat64(v189 as u64);
								break 'b19;
							}
						}
						'b22: {
							v199 = and_r(v153, splat(268435455u32 as u32));
							v200 = v81.wrapping_add(8u64);
							v201 = (((v200 as u64)) as *const u32).read_unaligned();
							v202 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v173, v66, v201);
							v203 = v81.wrapping_add(12u64);
							v204 = (((v203 as u64)) as *const u32).read_unaligned();
							v205 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v173, v66, v204);
							v206 = (((v164 as u64)) as *const u32).read_unaligned();
							v207 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v173, v66, v206);
							v208 = (((v105 as u64)) as *const u32).read_unaligned();
							v209 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v173, v66, v208);
							v210 = iee1fa81cb4fcddab(cx, fp.wrapping_add(27136), v173, v66, v141, v202, v205, v207, v209, v118, v144, v127, v168, 2u32);
							if v181 {
								v212 = (((v200 as u64)) as *const u32).read_unaligned();
								v213 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v179, v66, v212);
								v214 = (((v203 as u64)) as *const u32).read_unaligned();
								v215 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v179, v66, v214);
								v216 = (((v164 as u64)) as *const u32).read_unaligned();
								v217 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v179, v66, v216);
								v218 = (((v105 as u64)) as *const u32).read_unaligned();
								v219 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v179, v66, v218);
								v221 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v222 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v179, v66, v221);
								v223 = i9838f3c955063dec(cx, fp.wrapping_add(27136), v179, v66, v141, v213, v215, v217, v219, v118, v144, v127, v168, 2u32, v222, v199);
								v226 = v223;
								break 'b22;
							} else {
								v226 = splat(v57 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v190 {
								v228 = (((v200 as u64)) as *const u32).read_unaligned();
								v229 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v180, v66, v228);
								v230 = (((v203 as u64)) as *const u32).read_unaligned();
								v231 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v180, v66, v230);
								v232 = (((v164 as u64)) as *const u32).read_unaligned();
								v233 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v180, v66, v232);
								v234 = (((v105 as u64)) as *const u32).read_unaligned();
								v235 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v180, v66, v234);
								v237 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v238 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v180, v66, v237);
								v239 = i9838f3c955063dec(cx, fp.wrapping_add(27136), v180, v66, v141, v229, v231, v233, v235, v118, v144, v127, v168, 2u32, v238, v199);
								v240 = bsl_r(v180, v239, v226);
								v243 = v240;
								break 'b25;
							} else {
								v243 = v226;
								break 'b25;
							}
						}
						v244 = add_r(v199, v243);
						(v246, v247) = (v173, v244);
						'l26: loop {
							'b31: {
								v248 = any(&v246);
								if v248 {
									v259 = clt_r(v247, add_r(v199, v210));
									v260 = and_r(v246, v259);
									v261 = any(&v260);
									if v261 {
										ia47643895cfdaf66(cx, fp.wrapping_add(27136), v260, v198, v247);
										v265 = bic_r(v260, v172);
										v266 = any(&v265);
										if v266 {
											v269 = add_r(v247, splat(1u32 as u32));
											(v246, v247) = (v265, v269);
											continue 'l26;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							'b38: {
								v250 = ceq_r(v177, R([vdupq_n_u32(0); 2]));
								v252 = and_r(v250, cne_r(v243, splat(0u32 as u32)));
								v253 = v252;
								v254 = and_r(v173, v253);
								v255 = any(&v254);
								if v255 {
									v272 = (((v105 as u64)) as *const u32).read_unaligned();
									v273 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v254, v66, v272);
									v274 = v273.wrapping_add(328u64);
									v275 = { let mut b = bits(&v254); let mut o = [0; 8]; if b != 0 { let a = [(v274 as u64); 8]; let xs = words2(v243);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v278 = clt_r(add_r(v275, v243), v275);
									v279 = and_r(v254, v278);
									v280 = any(&v279);
									if v280 {
										{ let b = bits(&v279); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v274.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v255 {
									v288 = i085cbc02fb22247c(cx, fp.wrapping_add(27136), v254, v141, v168);
									v289 = bsl_r(v254, v288, v252);
									v292 = v289;
									break 'b41;
								} else {
									v292 = v252;
									break 'b41;
								}
							}
							'b46: {
								v293 = v292;
								v294 = and_r(v173, v293);
								v295 = any(&v294);
								if v295 {
									v297 = (((v105 as u64)) as *const u32).read_unaligned();
									v298 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v294, v66, v297);
									v299 = v298.wrapping_add(376u64);
									v300 = { let mut b = bits(&v294); let mut o = [0; 8]; if b != 0 { let a = [(v299 as u64); 8]; let xs = words2(v243);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v303 = clt_r(add_r(v300, v243), v300);
									v304 = and_r(v294, v303);
									v305 = any(&v304);
									if v305 {
										{ let b = bits(&v304); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v299.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b46;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							'b49: {
								v308 = v250;
								v309 = and_r(v173, v308);
								v310 = bic_r(v173, v308);
								v311 = any(&v309);
								if v311 {
									v317 = (((v200 as u64)) as *const u32).read_unaligned();
									v318 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v309, v66, v317);
									v319 = (((v203 as u64)) as *const u32).read_unaligned();
									v320 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v309, v66, v319);
									v321 = (((v164 as u64)) as *const u32).read_unaligned();
									v322 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v309, v66, v321);
									v323 = i87d34a77f7b9b7db(cx, fp.wrapping_add(27136), v309, v66, v141, v318, v320, v322, v118, v144, v127, v168);
									v326 = v323;
									break 'b49;
								} else {
									v326 = splat(v57 as u32);
									break 'b49;
								}
							}
							v327 = bsl_r(v310, splat(0u32 as u32), v326);
							v329 = cne_r(v327, splat(0u32 as u32));
							v330 = and_r(v173, v329);
							v331 = any(&v330);
							if v331 {
								v333 = (((v105 as u64)) as *const u32).read_unaligned();
								v334 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v330, v66, v333);
								v335 = v334.wrapping_add(336u64);
								v336 = { let mut b = bits(&v330); let mut o = [0; 8]; if b != 0 { let a = [(v335 as u64); 8]; let xs = words2(v327);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v339 = clt_r(add_r(v336, v327), v336);
								v340 = and_r(v330, v339);
								v341 = any(&v340);
								if v341 {
									{ let b = bits(&v340); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v335.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wv_gw_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i29f4a62821a5c6b2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	v3 = k;
	v10 = add64(a0, splat64(320u64 as u64));
	v11 = lda_u32(v10, v3);
	v12 = lda_u32(v10, v3);
	v14 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v12));
	v16 = lda_u32(add64(a0, splat64(324u64 as u64)), v3);
	v19 = add_r(v14, mul_r(mul_r(splat(8u32 as u32), v16), v11));
	return add_r(v19, mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), a1), splat(a2 as u32))));
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a16a128ad0708d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v35: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v49: R<4>;
	let mut v51: u64;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v70: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34) = (v1, 0u32, splat(v12 as u32), v6);
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v43 = clt_r(splat(v32 as u32), a3);
						v44 = and_r(v31, v43);
						v45 = any(&v44);
						if v45 {
							v49 = lda_u64(add64(a0, splat64(280u64 as u64)), v44);
							v51 = (4u32.wrapping_mul(v32) as u64);
							v55 = i1020574035d2dcf3(cx, fp.wrapping_add(4608), v44, a1, a2, and_r((lo::<2, 4>(shr64(v49, (v51 as u32) % 64))), splat(15u32 as u32)));
							v56 = ideb9da9d73ad0863(cx, fp.wrapping_add(4608), v44, a0, v32);
							v58 = ne64(v55, v56);
							v59 = and_r(v44, v58);
							v61 = lt64s(v55, v56);
							v62 = bic_r(v59, v61);
							v64 = bsl_r(v59, bsl_r(v62, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v33);
							v65 = orr_r(v34, v59);
							v66 = bic_r(v44, v65);
							v67 = any(&v66);
							if v67 {
								v70 = v32.wrapping_add(1u32);
								(v31, v32, v33, v34) = (v66, v70, v64, v65);
								continue 'l3;
							} else {
								(v37, v38) = (v65, v64);
								break 'b9;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b9;
						}
					} else {
						(v37, v38) = (v34, v33);
						break 'b9;
					}
				}
				v39 = bic_r(v1, v37);
				v40 = bsl_r(v39, splat((0i64 as i32) as u32), v38);
				v29 = v40;
				break 'b4;
			}
		} else {
			v27 = i10016b5923642eab(cx, fp.wrapping_add(0), v1, v15, v19, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a55d3eac503cdb2(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ie60c63e33eeb2e55(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `po_price_into`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a84ce1f18df4e12(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	'b3: {
		v0 = k;
		v6 = fla((fp as u64).wrapping_add(11776), 48);
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v18 = (fp as u64).wrapping_add(11776);
			v19 = (fp as u64).wrapping_add(31744);
			i62a2f28c6c304d57(cx, fp.wrapping_add(13824), v0, a0, a1, a2, a3, v18.wrapping_sub(v19));
			break 'b3;
		} else {
			v23 = (fp as u64).wrapping_add(11776);
			v24 = (fp as u64).wrapping_add(31744);
			id82deec524c15e14(cx, fp.wrapping_add(13824), v0, v7, v11, a2, a3, v23.wrapping_sub(v24));
			break 'b3;
		}
	}
	cpy(l64(a4), at((fp as u64).wrapping_add(11776), iota(0), 48), &v0, 48);
	return ;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a9d60733cd8a800(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v35: u64;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: bool;
	let mut v118: u32;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	v2 = k;
	v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v21, v22, v23, v24, v25, v26, v27) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v28 = any(&v21);
			if v28 {
				v56 = add_r(a2, splat(8u32 as u32));
				v59 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v21, v56), 1);
				v60 = clt_r(splat(v22 as u32), v59);
				v63 = and_r(v60, clt_r(v23, splat(2u32 as u32)));
				v64 = and_r(v21, v63);
				v65 = any(&v64);
				if v65 {
					'b9: {
						v68 = if1ec7d2038d1db45(cx, fp.wrapping_add(48640), v64, v19, a3, v22);
						v69 = ceq_r(v68, splat(4294967295u32 as u32));
						v70 = v69;
						v71 = bic_r(v64, v70);
						v72 = any(&v71);
						if v72 {
							v75 = idb500bad9c26858d(cx, fp.wrapping_add(48640), v71, a0, a1, a2, v22);
							v77 = bsl_r(v71, ceq_r(v75, R([vdupq_n_u32(0); 2])), v69);
							v80 = v77;
							break 'b9;
						} else {
							v80 = v69;
							break 'b9;
						}
					}
					'b14: {
						v81 = v80;
						v82 = and_r(v64, v81);
						v83 = bic_r(v64, v82);
						v84 = any(&v83);
						if v84 {
							'b15: {
								v87 = ceq_r(v23, splat(0u32 as u32));
								v88 = and_r(v83, v87);
								v89 = bic_r(v83, v87);
								v90 = any(&v88);
								if v90 {
									v99 = bsl_r(v88, v68, v24);
									v100 = i5f4d74d0de70b01a(cx, fp.wrapping_add(48640), v88, a0, a1, a2, v22);
									v101 = bsl_w(v88, v100, v25);
									(v104, v105) = (v99, v101);
									break 'b15;
								} else {
									(v104, v105) = (v24, v25);
									break 'b15;
								}
							}
							'b20: {
								v106 = any(&v89);
								if v106 {
									v108 = bsl_r(v89, v68, v26);
									v109 = i5f4d74d0de70b01a(cx, fp.wrapping_add(48640), v89, a0, a1, a2, v22);
									v110 = bsl_w(v89, v109, v27);
									(v113, v114) = (v108, v110);
									break 'b20;
								} else {
									(v113, v114) = (v26, v27);
									break 'b20;
								}
							}
							v116 = bsl_r(v83, add_r(v23, splat(1u32 as u32)), v23);
							(v93, v94, v95, v96, v97) = (v116, v104, v105, v113, v114);
							break 'b14;
						} else {
							(v93, v94, v95, v96, v97) = (v23, v24, v25, v26, v27);
							break 'b14;
						}
					}
					if v65 {
						v118 = v22.wrapping_add(1u32);
						(v21, v22, v23, v24, v25, v26, v27) = (v64, v118, v93, v94, v95, v96, v97);
						continue 'l1;
					} else {
						(v30, v31, v32, v33, v34) = (v93, v94, v96, v95, v97);
						break 'b6;
					}
				} else {
					(v30, v31, v32, v33, v34) = (v23, v24, v26, v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31, v32, v33, v34) = (v23, v24, v26, v25, v27);
				break 'b6;
			}
		}
		v35 = (fp as u64).wrapping_add(11776);
		v36 = (fp as u64).wrapping_add(67072);
		i5e56dafe18d4ec34(cx, fp.wrapping_add(48640), v2, a0, a4, v35.wrapping_sub(v36));
		v39 = fla((fp as u64).wrapping_add(12080), 384);
		stj_u32(v2, v30, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 384)) as *mut u8);
		v41 = fla((fp as u64).wrapping_add(12056), 384);
		v42 = cat_w(v31, R([vdupq_n_u32(0); 2]));
		stj_u64(v2, orr_r(v42, shl64(cat_w(v32, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 384)) as *mut u8);
		v47 = fla((fp as u64).wrapping_add(12040), 384);
		stj_u64(v2, v33, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 384)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(12048), 384);
		stj_u64(v2, v34, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 384)) as *mut u8);
		v51 = fla((fp as u64).wrapping_add(11776), 384);
		v52 = fla((fp as u64).wrapping_add(36352), 384);
		cpyb((fp as u64).wrapping_add(36352).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(11776), &v2, 384);
		return ;
	}
}

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2af163a574143956(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(52736);
		i05a0a2b81072f040(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true, v14.wrapping_sub(v15));
		v19 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v3, a0, v21);
		v23 = (fp as u64).wrapping_add(21248);
		v24 = (fp as u64).wrapping_add(35840);
		i19f34fa7df511e7d(cx, fp.wrapping_add(32768), v3, v22, v19, v23.wrapping_sub(v24));
		v27 = (((v20 as u64)) as *const u32).read_unaligned();
		v28 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v3, a0, v27);
		v30 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v31 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v3, a0, v30);
		v32 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v23 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (fp as u64).wrapping_add(28928);
		v38 = (fp as u64).wrapping_add(46592);
		i7e06558401bb4de0(cx, fp.wrapping_add(32768), v3, v31, v14, v36, v37.wrapping_sub(v38));
		v42 = (((v37.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v44 = (((v37.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v37.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v23 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v48 = (((v32 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			if ((v46 != 0u32)) {
				v61 = (((v42.wrapping_add(((v44.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v56 = v61;
				break 'b3;
			} else {
				v56 = 0u32;
				break 'b3;
			}
		}
	}
	return v56;
}

/// `k0_pass_keep_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b34f6a570d18d6a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i55b02ebd707150bd(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b4158d63ab61247(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ib86373b30ef07ca5(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

