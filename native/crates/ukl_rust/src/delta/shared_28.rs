//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `delta_work`, called.
pub(super) unsafe fn i72434da58628db53(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v24: R<2>;
	let mut v27: u64;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v96: R<4>;
	let mut v97: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<4>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<4>;
	let mut v109: R<4>;
	let mut v114: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v130: R<4>;
	let mut v142: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<4>;
	let mut v154: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<4>;
	let mut v181: R<4>;
	let mut v170: R<4>;
	let mut v182: bool;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v194: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v221: R<4>;
	let mut v210: R<4>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<4>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<4>;
	let mut v234: R<4>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v250: R<4>;
	let mut v262: bool;
	let mut v264: R<4>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: R<4>;
	let mut v276: R<4>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: R<4>;
	let mut v274: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v290: R<4>;
	let mut v302: bool;
	let mut v304: R<4>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<4>;
	let mut v316: R<4>;
	let mut v318: R<2>;
	let mut v319: R<4>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v329: R<4>;
	let mut v314: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v341: R<4>;
	let mut v330: R<4>;
	let mut v342: bool;
	let mut v344: R<4>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v353: R<4>;
	let mut v356: R<4>;
	let mut v358: R<2>;
	let mut v359: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<4>;
	let mut v354: R<4>;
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
	let mut v399: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v409: R<4>;
	let mut v394: R<4>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v416: R<2>;
	let mut v418: R<4>;
	let mut v421: R<4>;
	let mut v410: R<4>;
	let mut v422: bool;
	let mut v424: R<4>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v433: R<4>;
	let mut v436: R<4>;
	let mut v438: R<2>;
	let mut v439: R<4>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v449: R<4>;
	let mut v434: R<4>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v456: R<2>;
	let mut v458: R<4>;
	let mut v461: R<4>;
	let mut v450: R<4>;
	let mut v462: bool;
	let mut v464: R<4>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v473: R<4>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v489: R<4>;
	let mut v474: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v496: R<2>;
	let mut v498: R<4>;
	let mut v501: R<4>;
	let mut v490: R<4>;
	let mut v502: bool;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v513: R<4>;
	let mut v516: R<4>;
	let mut v518: R<2>;
	let mut v519: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v529: R<4>;
	let mut v514: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v536: R<2>;
	let mut v538: R<4>;
	let mut v541: R<4>;
	let mut v530: R<4>;
	let mut v542: bool;
	let mut v544: R<4>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v553: R<4>;
	let mut v556: R<4>;
	let mut v558: R<2>;
	let mut v559: R<4>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v569: R<4>;
	let mut v554: R<4>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v576: R<2>;
	let mut v578: R<4>;
	let mut v581: R<4>;
	let mut v570: R<4>;
	let mut v582: bool;
	let mut v584: R<4>;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v593: R<4>;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v599: R<4>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v609: R<4>;
	let mut v594: R<4>;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v616: R<2>;
	let mut v618: R<4>;
	let mut v621: R<4>;
	let mut v610: R<4>;
	let mut v622: bool;
	let mut v624: R<4>;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v633: R<4>;
	let mut v636: R<4>;
	let mut v638: R<2>;
	let mut v639: R<4>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v649: R<4>;
	let mut v634: R<4>;
	let mut v653: R<4>;
	let mut v654: R<4>;
	let mut v656: R<2>;
	let mut v658: R<4>;
	let mut v661: R<4>;
	let mut v650: R<4>;
	let mut v662: bool;
	let mut v664: R<4>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: bool;
	let mut v673: R<4>;
	let mut v676: R<4>;
	let mut v678: R<2>;
	let mut v679: R<4>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v689: R<4>;
	let mut v674: R<4>;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v696: R<2>;
	let mut v698: R<4>;
	let mut v701: R<4>;
	let mut v690: R<4>;
	let mut v702: bool;
	let mut v704: R<4>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v713: R<4>;
	let mut v716: R<4>;
	let mut v718: R<2>;
	let mut v719: R<4>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v729: R<4>;
	let mut v714: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v736: R<2>;
	let mut v738: R<4>;
	let mut v741: R<4>;
	let mut v730: R<4>;
	let mut v742: bool;
	let mut v744: R<4>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v753: R<4>;
	let mut v756: R<4>;
	let mut v758: R<2>;
	let mut v759: R<4>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v769: R<4>;
	let mut v754: R<4>;
	let mut v773: R<4>;
	let mut v774: R<4>;
	let mut v776: R<2>;
	let mut v778: R<4>;
	let mut v781: R<4>;
	let mut v770: R<4>;
	let mut v782: bool;
	let mut v784: R<4>;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v793: R<4>;
	let mut v796: R<4>;
	let mut v798: R<2>;
	let mut v799: R<4>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v809: R<4>;
	let mut v794: R<4>;
	let mut v813: R<4>;
	let mut v814: R<4>;
	let mut v816: R<2>;
	let mut v818: R<4>;
	let mut v821: R<4>;
	let mut v810: R<4>;
	let mut v822: bool;
	let mut v824: R<4>;
	let mut v826: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v833: R<4>;
	let mut v836: R<4>;
	let mut v838: R<2>;
	let mut v839: R<4>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v849: R<4>;
	let mut v834: R<4>;
	let mut v853: R<4>;
	let mut v854: R<4>;
	let mut v856: R<2>;
	let mut v858: R<4>;
	let mut v861: R<4>;
	let mut v850: R<4>;
	let mut v862: bool;
	let mut v864: R<4>;
	let mut v867: R<4>;
	let mut v868: R<4>;
	'b5: {
		v24 = k;
		v27 = 0u64;
		v51 = lda_u64(a0, v24);
		v52 = lda_u64(v51, v24);
		v53 = lda_u64(a0, v24);
		v54 = add64(v53, splat64(8u64 as u64));
		v58 = add64(v54, mul64(sub64(v52, splat64(1u64 as u64)), splat64(32u64 as u64)));
		v59 = eq64(v52, splat64(0u64 as u64));
		v60 = v59;
		v61 = bic_r(v24, v60);
		v62 = lda_u32(v58, v61);
		v65 = orr_r(v59, cne_r(v62, splat(4294967295u32 as u32)));
		v66 = and_r(v24, v65);
		v67 = bic_r(v24, v66);
		v68 = any(&v67);
		if v68 {
			'b6: {
				v70 = add64(a0, splat64(168u64 as u64));
				v71 = lda_u64(v70, v67);
				v73 = lda_u32(add64(v71, splat64(0u64 as u64)), v67);
				v74 = add64(v58, splat64(16u64 as u64));
				v75 = lda_u64(v74, v67);
				v79 = ceq_r(v73, (lo::<2, 4>(shr64(v75, (32u64 as u32) % 64))));
				v80 = and_r(v67, v79);
				v81 = bic_r(v67, v79);
				v82 = any(&v80);
				if v82 {
					v88 = lda_u64(add64(a0, splat64(8u64 as u64)), v80);
					v89 = lda_u64(v70, v80);
					v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v80);
					v93 = sub64(v88, cat_w(v91, R([vdupq_n_u32(0); 2])));
					v96 = v93;
					break 'b6;
				} else {
					v96 = splat64(v27 as u64);
					break 'b6;
				}
			}
			'b11: {
				v97 = any(&v81);
				if v97 {
					'b14: {
						v99 = lda_u64(v70, v81);
						v101 = lda_u32(add64(v99, splat64(0u64 as u64)), v81);
						v103 = ceq_r(v101, splat(0u32 as u32));
						v104 = bic_r(v81, v103);
						v105 = any(&v104);
						if v105 {
							'b15: {
								v116 = lda_u64(v70, v104);
								v118 = lda_u32(add64(v116, splat64(8u64 as u64)), v104);
								v119 = lda_u64(v74, v104);
								v123 = ceq_r(v118, (lo::<2, 4>(shr64(v119, (32u64 as u32) % 64))));
								v124 = and_r(v104, v123);
								v125 = bic_r(v104, v123);
								v126 = any(&v124);
								if v126 {
									v133 = lda_u64(add64(a0, splat64(16u64 as u64)), v124);
									v134 = lda_u64(v70, v124);
									v136 = lda_u32(add64(v134, splat64(12u64 as u64)), v124);
									v138 = sub64(v133, cat_w(v136, R([vdupq_n_u32(0); 2])));
									v141 = v138;
									break 'b15;
								} else {
									v141 = splat64(v27 as u64);
									break 'b15;
								}
							}
							'b20: {
								v142 = any(&v125);
								if v142 {
									'b23: {
										v144 = lda_u64(v70, v125);
										v146 = lda_u32(add64(v144, splat64(8u64 as u64)), v125);
										v148 = ceq_r(v146, splat(0u32 as u32));
										v149 = bic_r(v125, v148);
										v150 = any(&v149);
										if v150 {
											'b24: {
												v156 = lda_u64(v70, v149);
												v158 = lda_u32(add64(v156, splat64(16u64 as u64)), v149);
												v159 = lda_u64(v74, v149);
												v163 = ceq_r(v158, (lo::<2, 4>(shr64(v159, (32u64 as u32) % 64))));
												v164 = and_r(v149, v163);
												v165 = bic_r(v149, v163);
												v166 = any(&v164);
												if v166 {
													v173 = lda_u64(add64(a0, splat64(24u64 as u64)), v164);
													v174 = lda_u64(v70, v164);
													v176 = lda_u32(add64(v174, splat64(20u64 as u64)), v164);
													v178 = sub64(v173, cat_w(v176, R([vdupq_n_u32(0); 2])));
													v181 = v178;
													break 'b24;
												} else {
													v181 = splat64(v27 as u64);
													break 'b24;
												}
											}
											'b29: {
												v182 = any(&v165);
												if v182 {
													'b32: {
														v184 = lda_u64(v70, v165);
														v186 = lda_u32(add64(v184, splat64(16u64 as u64)), v165);
														v188 = ceq_r(v186, splat(0u32 as u32));
														v189 = bic_r(v165, v188);
														v190 = any(&v189);
														if v190 {
															'b33: {
																v196 = lda_u64(v70, v189);
																v198 = lda_u32(add64(v196, splat64(24u64 as u64)), v189);
																v199 = lda_u64(v74, v189);
																v203 = ceq_r(v198, (lo::<2, 4>(shr64(v199, (32u64 as u32) % 64))));
																v204 = and_r(v189, v203);
																v205 = bic_r(v189, v203);
																v206 = any(&v204);
																if v206 {
																	v213 = lda_u64(add64(a0, splat64(32u64 as u64)), v204);
																	v214 = lda_u64(v70, v204);
																	v216 = lda_u32(add64(v214, splat64(28u64 as u64)), v204);
																	v218 = sub64(v213, cat_w(v216, R([vdupq_n_u32(0); 2])));
																	v221 = v218;
																	break 'b33;
																} else {
																	v221 = splat64(v27 as u64);
																	break 'b33;
																}
															}
															'b38: {
																v222 = any(&v205);
																if v222 {
																	'b41: {
																		v224 = lda_u64(v70, v205);
																		v226 = lda_u32(add64(v224, splat64(24u64 as u64)), v205);
																		v228 = ceq_r(v226, splat(0u32 as u32));
																		v229 = bic_r(v205, v228);
																		v230 = any(&v229);
																		if v230 {
																			'b42: {
																				v236 = lda_u64(v70, v229);
																				v238 = lda_u32(add64(v236, splat64(32u64 as u64)), v229);
																				v239 = lda_u64(v74, v229);
																				v243 = ceq_r(v238, (lo::<2, 4>(shr64(v239, (32u64 as u32) % 64))));
																				v244 = and_r(v229, v243);
																				v245 = bic_r(v229, v243);
																				v246 = any(&v244);
																				if v246 {
																					v253 = lda_u64(add64(a0, splat64(40u64 as u64)), v244);
																					v254 = lda_u64(v70, v244);
																					v256 = lda_u32(add64(v254, splat64(36u64 as u64)), v244);
																					v258 = sub64(v253, cat_w(v256, R([vdupq_n_u32(0); 2])));
																					v261 = v258;
																					break 'b42;
																				} else {
																					v261 = splat64(v27 as u64);
																					break 'b42;
																				}
																			}
																			'b47: {
																				v262 = any(&v245);
																				if v262 {
																					'b50: {
																						v264 = lda_u64(v70, v245);
																						v266 = lda_u32(add64(v264, splat64(32u64 as u64)), v245);
																						v268 = ceq_r(v266, splat(0u32 as u32));
																						v269 = bic_r(v245, v268);
																						v270 = any(&v269);
																						if v270 {
																							'b51: {
																								v276 = lda_u64(v70, v269);
																								v278 = lda_u32(add64(v276, splat64(40u64 as u64)), v269);
																								v279 = lda_u64(v74, v269);
																								v283 = ceq_r(v278, (lo::<2, 4>(shr64(v279, (32u64 as u32) % 64))));
																								v284 = and_r(v269, v283);
																								v285 = bic_r(v269, v283);
																								v286 = any(&v284);
																								if v286 {
																									v293 = lda_u64(add64(a0, splat64(48u64 as u64)), v284);
																									v294 = lda_u64(v70, v284);
																									v296 = lda_u32(add64(v294, splat64(44u64 as u64)), v284);
																									v298 = sub64(v293, cat_w(v296, R([vdupq_n_u32(0); 2])));
																									v301 = v298;
																									break 'b51;
																								} else {
																									v301 = splat64(v27 as u64);
																									break 'b51;
																								}
																							}
																							'b56: {
																								v302 = any(&v285);
																								if v302 {
																									'b59: {
																										v304 = lda_u64(v70, v285);
																										v306 = lda_u32(add64(v304, splat64(40u64 as u64)), v285);
																										v308 = ceq_r(v306, splat(0u32 as u32));
																										v309 = bic_r(v285, v308);
																										v310 = any(&v309);
																										if v310 {
																											'b60: {
																												v316 = lda_u64(v70, v309);
																												v318 = lda_u32(add64(v316, splat64(48u64 as u64)), v309);
																												v319 = lda_u64(v74, v309);
																												v323 = ceq_r(v318, (lo::<2, 4>(shr64(v319, (32u64 as u32) % 64))));
																												v324 = and_r(v309, v323);
																												v325 = bic_r(v309, v323);
																												v326 = any(&v324);
																												if v326 {
																													v333 = lda_u64(add64(a0, splat64(56u64 as u64)), v324);
																													v334 = lda_u64(v70, v324);
																													v336 = lda_u32(add64(v334, splat64(52u64 as u64)), v324);
																													v338 = sub64(v333, cat_w(v336, R([vdupq_n_u32(0); 2])));
																													v341 = v338;
																													break 'b60;
																												} else {
																													v341 = splat64(v27 as u64);
																													break 'b60;
																												}
																											}
																											'b65: {
																												v342 = any(&v325);
																												if v342 {
																													'b68: {
																														v344 = lda_u64(v70, v325);
																														v346 = lda_u32(add64(v344, splat64(48u64 as u64)), v325);
																														v348 = ceq_r(v346, splat(0u32 as u32));
																														v349 = bic_r(v325, v348);
																														v350 = any(&v349);
																														if v350 {
																															'b69: {
																																v356 = lda_u64(v70, v349);
																																v358 = lda_u32(add64(v356, splat64(56u64 as u64)), v349);
																																v359 = lda_u64(v74, v349);
																																v363 = ceq_r(v358, (lo::<2, 4>(shr64(v359, (32u64 as u32) % 64))));
																																v364 = and_r(v349, v363);
																																v365 = bic_r(v349, v363);
																																v366 = any(&v364);
																																if v366 {
																																	v373 = lda_u64(add64(a0, splat64(64u64 as u64)), v364);
																																	v374 = lda_u64(v70, v364);
																																	v376 = lda_u32(add64(v374, splat64(60u64 as u64)), v364);
																																	v378 = sub64(v373, cat_w(v376, R([vdupq_n_u32(0); 2])));
																																	v381 = v378;
																																	break 'b69;
																																} else {
																																	v381 = splat64(v27 as u64);
																																	break 'b69;
																																}
																															}
																															'b74: {
																																v382 = any(&v365);
																																if v382 {
																																	'b77: {
																																		v384 = lda_u64(v70, v365);
																																		v386 = lda_u32(add64(v384, splat64(56u64 as u64)), v365);
																																		v388 = ceq_r(v386, splat(0u32 as u32));
																																		v389 = bic_r(v365, v388);
																																		v390 = any(&v389);
																																		if v390 {
																																			'b78: {
																																				v396 = lda_u64(v70, v389);
																																				v398 = lda_u32(add64(v396, splat64(64u64 as u64)), v389);
																																				v399 = lda_u64(v74, v389);
																																				v403 = ceq_r(v398, (lo::<2, 4>(shr64(v399, (32u64 as u32) % 64))));
																																				v404 = and_r(v389, v403);
																																				v405 = bic_r(v389, v403);
																																				v406 = any(&v404);
																																				if v406 {
																																					v413 = lda_u64(add64(a0, splat64(72u64 as u64)), v404);
																																					v414 = lda_u64(v70, v404);
																																					v416 = lda_u32(add64(v414, splat64(68u64 as u64)), v404);
																																					v418 = sub64(v413, cat_w(v416, R([vdupq_n_u32(0); 2])));
																																					v421 = v418;
																																					break 'b78;
																																				} else {
																																					v421 = splat64(v27 as u64);
																																					break 'b78;
																																				}
																																			}
																																			'b83: {
																																				v422 = any(&v405);
																																				if v422 {
																																					'b86: {
																																						v424 = lda_u64(v70, v405);
																																						v426 = lda_u32(add64(v424, splat64(64u64 as u64)), v405);
																																						v428 = ceq_r(v426, splat(0u32 as u32));
																																						v429 = bic_r(v405, v428);
																																						v430 = any(&v429);
																																						if v430 {
																																							'b87: {
																																								v436 = lda_u64(v70, v429);
																																								v438 = lda_u32(add64(v436, splat64(72u64 as u64)), v429);
																																								v439 = lda_u64(v74, v429);
																																								v443 = ceq_r(v438, (lo::<2, 4>(shr64(v439, (32u64 as u32) % 64))));
																																								v444 = and_r(v429, v443);
																																								v445 = bic_r(v429, v443);
																																								v446 = any(&v444);
																																								if v446 {
																																									v453 = lda_u64(add64(a0, splat64(80u64 as u64)), v444);
																																									v454 = lda_u64(v70, v444);
																																									v456 = lda_u32(add64(v454, splat64(76u64 as u64)), v444);
																																									v458 = sub64(v453, cat_w(v456, R([vdupq_n_u32(0); 2])));
																																									v461 = v458;
																																									break 'b87;
																																								} else {
																																									v461 = splat64(v27 as u64);
																																									break 'b87;
																																								}
																																							}
																																							'b92: {
																																								v462 = any(&v445);
																																								if v462 {
																																									'b95: {
																																										v464 = lda_u64(v70, v445);
																																										v466 = lda_u32(add64(v464, splat64(72u64 as u64)), v445);
																																										v468 = ceq_r(v466, splat(0u32 as u32));
																																										v469 = bic_r(v445, v468);
																																										v470 = any(&v469);
																																										if v470 {
																																											'b96: {
																																												v476 = lda_u64(v70, v469);
																																												v478 = lda_u32(add64(v476, splat64(80u64 as u64)), v469);
																																												v479 = lda_u64(v74, v469);
																																												v483 = ceq_r(v478, (lo::<2, 4>(shr64(v479, (32u64 as u32) % 64))));
																																												v484 = and_r(v469, v483);
																																												v485 = bic_r(v469, v483);
																																												v486 = any(&v484);
																																												if v486 {
																																													v493 = lda_u64(add64(a0, splat64(88u64 as u64)), v484);
																																													v494 = lda_u64(v70, v484);
																																													v496 = lda_u32(add64(v494, splat64(84u64 as u64)), v484);
																																													v498 = sub64(v493, cat_w(v496, R([vdupq_n_u32(0); 2])));
																																													v501 = v498;
																																													break 'b96;
																																												} else {
																																													v501 = splat64(v27 as u64);
																																													break 'b96;
																																												}
																																											}
																																											'b101: {
																																												v502 = any(&v485);
																																												if v502 {
																																													'b104: {
																																														v504 = lda_u64(v70, v485);
																																														v506 = lda_u32(add64(v504, splat64(80u64 as u64)), v485);
																																														v508 = ceq_r(v506, splat(0u32 as u32));
																																														v509 = bic_r(v485, v508);
																																														v510 = any(&v509);
																																														if v510 {
																																															'b105: {
																																																v516 = lda_u64(v70, v509);
																																																v518 = lda_u32(add64(v516, splat64(88u64 as u64)), v509);
																																																v519 = lda_u64(v74, v509);
																																																v523 = ceq_r(v518, (lo::<2, 4>(shr64(v519, (32u64 as u32) % 64))));
																																																v524 = and_r(v509, v523);
																																																v525 = bic_r(v509, v523);
																																																v526 = any(&v524);
																																																if v526 {
																																																	v533 = lda_u64(add64(a0, splat64(96u64 as u64)), v524);
																																																	v534 = lda_u64(v70, v524);
																																																	v536 = lda_u32(add64(v534, splat64(92u64 as u64)), v524);
																																																	v538 = sub64(v533, cat_w(v536, R([vdupq_n_u32(0); 2])));
																																																	v541 = v538;
																																																	break 'b105;
																																																} else {
																																																	v541 = splat64(v27 as u64);
																																																	break 'b105;
																																																}
																																															}
																																															'b110: {
																																																v542 = any(&v525);
																																																if v542 {
																																																	'b113: {
																																																		v544 = lda_u64(v70, v525);
																																																		v546 = lda_u32(add64(v544, splat64(88u64 as u64)), v525);
																																																		v548 = ceq_r(v546, splat(0u32 as u32));
																																																		v549 = bic_r(v525, v548);
																																																		v550 = any(&v549);
																																																		if v550 {
																																																			'b114: {
																																																				v556 = lda_u64(v70, v549);
																																																				v558 = lda_u32(add64(v556, splat64(96u64 as u64)), v549);
																																																				v559 = lda_u64(v74, v549);
																																																				v563 = ceq_r(v558, (lo::<2, 4>(shr64(v559, (32u64 as u32) % 64))));
																																																				v564 = and_r(v549, v563);
																																																				v565 = bic_r(v549, v563);
																																																				v566 = any(&v564);
																																																				if v566 {
																																																					v573 = lda_u64(add64(a0, splat64(104u64 as u64)), v564);
																																																					v574 = lda_u64(v70, v564);
																																																					v576 = lda_u32(add64(v574, splat64(100u64 as u64)), v564);
																																																					v578 = sub64(v573, cat_w(v576, R([vdupq_n_u32(0); 2])));
																																																					v581 = v578;
																																																					break 'b114;
																																																				} else {
																																																					v581 = splat64(v27 as u64);
																																																					break 'b114;
																																																				}
																																																			}
																																																			'b119: {
																																																				v582 = any(&v565);
																																																				if v582 {
																																																					'b122: {
																																																						v584 = lda_u64(v70, v565);
																																																						v586 = lda_u32(add64(v584, splat64(96u64 as u64)), v565);
																																																						v588 = ceq_r(v586, splat(0u32 as u32));
																																																						v589 = bic_r(v565, v588);
																																																						v590 = any(&v589);
																																																						if v590 {
																																																							'b123: {
																																																								v596 = lda_u64(v70, v589);
																																																								v598 = lda_u32(add64(v596, splat64(104u64 as u64)), v589);
																																																								v599 = lda_u64(v74, v589);
																																																								v603 = ceq_r(v598, (lo::<2, 4>(shr64(v599, (32u64 as u32) % 64))));
																																																								v604 = and_r(v589, v603);
																																																								v605 = bic_r(v589, v603);
																																																								v606 = any(&v604);
																																																								if v606 {
																																																									v613 = lda_u64(add64(a0, splat64(112u64 as u64)), v604);
																																																									v614 = lda_u64(v70, v604);
																																																									v616 = lda_u32(add64(v614, splat64(108u64 as u64)), v604);
																																																									v618 = sub64(v613, cat_w(v616, R([vdupq_n_u32(0); 2])));
																																																									v621 = v618;
																																																									break 'b123;
																																																								} else {
																																																									v621 = splat64(v27 as u64);
																																																									break 'b123;
																																																								}
																																																							}
																																																							'b128: {
																																																								v622 = any(&v605);
																																																								if v622 {
																																																									'b131: {
																																																										v624 = lda_u64(v70, v605);
																																																										v626 = lda_u32(add64(v624, splat64(104u64 as u64)), v605);
																																																										v628 = ceq_r(v626, splat(0u32 as u32));
																																																										v629 = bic_r(v605, v628);
																																																										v630 = any(&v629);
																																																										if v630 {
																																																											'b132: {
																																																												v636 = lda_u64(v70, v629);
																																																												v638 = lda_u32(add64(v636, splat64(112u64 as u64)), v629);
																																																												v639 = lda_u64(v74, v629);
																																																												v643 = ceq_r(v638, (lo::<2, 4>(shr64(v639, (32u64 as u32) % 64))));
																																																												v644 = and_r(v629, v643);
																																																												v645 = bic_r(v629, v643);
																																																												v646 = any(&v644);
																																																												if v646 {
																																																													v653 = lda_u64(add64(a0, splat64(120u64 as u64)), v644);
																																																													v654 = lda_u64(v70, v644);
																																																													v656 = lda_u32(add64(v654, splat64(116u64 as u64)), v644);
																																																													v658 = sub64(v653, cat_w(v656, R([vdupq_n_u32(0); 2])));
																																																													v661 = v658;
																																																													break 'b132;
																																																												} else {
																																																													v661 = splat64(v27 as u64);
																																																													break 'b132;
																																																												}
																																																											}
																																																											'b137: {
																																																												v662 = any(&v645);
																																																												if v662 {
																																																													'b140: {
																																																														v664 = lda_u64(v70, v645);
																																																														v666 = lda_u32(add64(v664, splat64(112u64 as u64)), v645);
																																																														v668 = ceq_r(v666, splat(0u32 as u32));
																																																														v669 = bic_r(v645, v668);
																																																														v670 = any(&v669);
																																																														if v670 {
																																																															'b141: {
																																																																v676 = lda_u64(v70, v669);
																																																																v678 = lda_u32(add64(v676, splat64(120u64 as u64)), v669);
																																																																v679 = lda_u64(v74, v669);
																																																																v683 = ceq_r(v678, (lo::<2, 4>(shr64(v679, (32u64 as u32) % 64))));
																																																																v684 = and_r(v669, v683);
																																																																v685 = bic_r(v669, v683);
																																																																v686 = any(&v684);
																																																																if v686 {
																																																																	v693 = lda_u64(add64(a0, splat64(128u64 as u64)), v684);
																																																																	v694 = lda_u64(v70, v684);
																																																																	v696 = lda_u32(add64(v694, splat64(124u64 as u64)), v684);
																																																																	v698 = sub64(v693, cat_w(v696, R([vdupq_n_u32(0); 2])));
																																																																	v701 = v698;
																																																																	break 'b141;
																																																																} else {
																																																																	v701 = splat64(v27 as u64);
																																																																	break 'b141;
																																																																}
																																																															}
																																																															'b146: {
																																																																v702 = any(&v685);
																																																																if v702 {
																																																																	'b149: {
																																																																		v704 = lda_u64(v70, v685);
																																																																		v706 = lda_u32(add64(v704, splat64(120u64 as u64)), v685);
																																																																		v708 = ceq_r(v706, splat(0u32 as u32));
																																																																		v709 = bic_r(v685, v708);
																																																																		v710 = any(&v709);
																																																																		if v710 {
																																																																			'b150: {
																																																																				v716 = lda_u64(v70, v709);
																																																																				v718 = lda_u32(add64(v716, splat64(128u64 as u64)), v709);
																																																																				v719 = lda_u64(v74, v709);
																																																																				v723 = ceq_r(v718, (lo::<2, 4>(shr64(v719, (32u64 as u32) % 64))));
																																																																				v724 = and_r(v709, v723);
																																																																				v725 = bic_r(v709, v723);
																																																																				v726 = any(&v724);
																																																																				if v726 {
																																																																					v733 = lda_u64(add64(a0, splat64(136u64 as u64)), v724);
																																																																					v734 = lda_u64(v70, v724);
																																																																					v736 = lda_u32(add64(v734, splat64(132u64 as u64)), v724);
																																																																					v738 = sub64(v733, cat_w(v736, R([vdupq_n_u32(0); 2])));
																																																																					v741 = v738;
																																																																					break 'b150;
																																																																				} else {
																																																																					v741 = splat64(v27 as u64);
																																																																					break 'b150;
																																																																				}
																																																																			}
																																																																			'b155: {
																																																																				v742 = any(&v725);
																																																																				if v742 {
																																																																					'b158: {
																																																																						v744 = lda_u64(v70, v725);
																																																																						v746 = lda_u32(add64(v744, splat64(128u64 as u64)), v725);
																																																																						v748 = ceq_r(v746, splat(0u32 as u32));
																																																																						v749 = bic_r(v725, v748);
																																																																						v750 = any(&v749);
																																																																						if v750 {
																																																																							'b159: {
																																																																								v756 = lda_u64(v70, v749);
																																																																								v758 = lda_u32(add64(v756, splat64(136u64 as u64)), v749);
																																																																								v759 = lda_u64(v74, v749);
																																																																								v763 = ceq_r(v758, (lo::<2, 4>(shr64(v759, (32u64 as u32) % 64))));
																																																																								v764 = and_r(v749, v763);
																																																																								v765 = bic_r(v749, v763);
																																																																								v766 = any(&v764);
																																																																								if v766 {
																																																																									v773 = lda_u64(add64(a0, splat64(144u64 as u64)), v764);
																																																																									v774 = lda_u64(v70, v764);
																																																																									v776 = lda_u32(add64(v774, splat64(140u64 as u64)), v764);
																																																																									v778 = sub64(v773, cat_w(v776, R([vdupq_n_u32(0); 2])));
																																																																									v781 = v778;
																																																																									break 'b159;
																																																																								} else {
																																																																									v781 = splat64(v27 as u64);
																																																																									break 'b159;
																																																																								}
																																																																							}
																																																																							'b164: {
																																																																								v782 = any(&v765);
																																																																								if v782 {
																																																																									'b167: {
																																																																										v784 = lda_u64(v70, v765);
																																																																										v786 = lda_u32(add64(v784, splat64(136u64 as u64)), v765);
																																																																										v788 = ceq_r(v786, splat(0u32 as u32));
																																																																										v789 = bic_r(v765, v788);
																																																																										v790 = any(&v789);
																																																																										if v790 {
																																																																											'b168: {
																																																																												v796 = lda_u64(v70, v789);
																																																																												v798 = lda_u32(add64(v796, splat64(144u64 as u64)), v789);
																																																																												v799 = lda_u64(v74, v789);
																																																																												v803 = ceq_r(v798, (lo::<2, 4>(shr64(v799, (32u64 as u32) % 64))));
																																																																												v804 = and_r(v789, v803);
																																																																												v805 = bic_r(v789, v803);
																																																																												v806 = any(&v804);
																																																																												if v806 {
																																																																													v813 = lda_u64(add64(a0, splat64(152u64 as u64)), v804);
																																																																													v814 = lda_u64(v70, v804);
																																																																													v816 = lda_u32(add64(v814, splat64(148u64 as u64)), v804);
																																																																													v818 = sub64(v813, cat_w(v816, R([vdupq_n_u32(0); 2])));
																																																																													v821 = v818;
																																																																													break 'b168;
																																																																												} else {
																																																																													v821 = splat64(v27 as u64);
																																																																													break 'b168;
																																																																												}
																																																																											}
																																																																											'b173: {
																																																																												v822 = any(&v805);
																																																																												if v822 {
																																																																													'b176: {
																																																																														v824 = lda_u64(v70, v805);
																																																																														v826 = lda_u32(add64(v824, splat64(144u64 as u64)), v805);
																																																																														v828 = ceq_r(v826, splat(0u32 as u32));
																																																																														v829 = bic_r(v805, v828);
																																																																														v830 = any(&v829);
																																																																														if v830 {
																																																																															'b177: {
																																																																																v836 = lda_u64(v70, v829);
																																																																																v838 = lda_u32(add64(v836, splat64(152u64 as u64)), v829);
																																																																																v839 = lda_u64(v74, v829);
																																																																																v843 = ceq_r(v838, (lo::<2, 4>(shr64(v839, (32u64 as u32) % 64))));
																																																																																v844 = and_r(v829, v843);
																																																																																v845 = bic_r(v829, v843);
																																																																																v846 = any(&v844);
																																																																																if v846 {
																																																																																	v853 = lda_u64(add64(a0, splat64(160u64 as u64)), v844);
																																																																																	v854 = lda_u64(v70, v844);
																																																																																	v856 = lda_u32(add64(v854, splat64(156u64 as u64)), v844);
																																																																																	v858 = sub64(v853, cat_w(v856, R([vdupq_n_u32(0); 2])));
																																																																																	v861 = v858;
																																																																																	break 'b177;
																																																																																} else {
																																																																																	v861 = splat64(v27 as u64);
																																																																																	break 'b177;
																																																																																}
																																																																															}
																																																																															'b180: {
																																																																																v862 = any(&v845);
																																																																																if v862 {
																																																																																	v864 = bsl_w(v845, splat64(0u64 as u64), v861);
																																																																																	v867 = v864;
																																																																																	break 'b180;
																																																																																} else {
																																																																																	v867 = v861;
																																																																																	break 'b180;
																																																																																}
																																																																															}
																																																																															v868 = bsl_w(v829, v867, splat64(0u64 as u64));
																																																																															v849 = v868;
																																																																															break 'b176;
																																																																														} else {
																																																																															v849 = splat64(0u64 as u64);
																																																																															break 'b176;
																																																																														}
																																																																													}
																																																																													v850 = bsl_w(v805, v849, v821);
																																																																													v833 = v850;
																																																																													break 'b173;
																																																																												} else {
																																																																													v833 = v821;
																																																																													break 'b173;
																																																																												}
																																																																											}
																																																																											v834 = bsl_w(v789, v833, splat64(0u64 as u64));
																																																																											v809 = v834;
																																																																											break 'b167;
																																																																										} else {
																																																																											v809 = splat64(0u64 as u64);
																																																																											break 'b167;
																																																																										}
																																																																									}
																																																																									v810 = bsl_w(v765, v809, v781);
																																																																									v793 = v810;
																																																																									break 'b164;
																																																																								} else {
																																																																									v793 = v781;
																																																																									break 'b164;
																																																																								}
																																																																							}
																																																																							v794 = bsl_w(v749, v793, splat64(0u64 as u64));
																																																																							v769 = v794;
																																																																							break 'b158;
																																																																						} else {
																																																																							v769 = splat64(0u64 as u64);
																																																																							break 'b158;
																																																																						}
																																																																					}
																																																																					v770 = bsl_w(v725, v769, v741);
																																																																					v753 = v770;
																																																																					break 'b155;
																																																																				} else {
																																																																					v753 = v741;
																																																																					break 'b155;
																																																																				}
																																																																			}
																																																																			v754 = bsl_w(v709, v753, splat64(0u64 as u64));
																																																																			v729 = v754;
																																																																			break 'b149;
																																																																		} else {
																																																																			v729 = splat64(0u64 as u64);
																																																																			break 'b149;
																																																																		}
																																																																	}
																																																																	v730 = bsl_w(v685, v729, v701);
																																																																	v713 = v730;
																																																																	break 'b146;
																																																																} else {
																																																																	v713 = v701;
																																																																	break 'b146;
																																																																}
																																																															}
																																																															v714 = bsl_w(v669, v713, splat64(0u64 as u64));
																																																															v689 = v714;
																																																															break 'b140;
																																																														} else {
																																																															v689 = splat64(0u64 as u64);
																																																															break 'b140;
																																																														}
																																																													}
																																																													v690 = bsl_w(v645, v689, v661);
																																																													v673 = v690;
																																																													break 'b137;
																																																												} else {
																																																													v673 = v661;
																																																													break 'b137;
																																																												}
																																																											}
																																																											v674 = bsl_w(v629, v673, splat64(0u64 as u64));
																																																											v649 = v674;
																																																											break 'b131;
																																																										} else {
																																																											v649 = splat64(0u64 as u64);
																																																											break 'b131;
																																																										}
																																																									}
																																																									v650 = bsl_w(v605, v649, v621);
																																																									v633 = v650;
																																																									break 'b128;
																																																								} else {
																																																									v633 = v621;
																																																									break 'b128;
																																																								}
																																																							}
																																																							v634 = bsl_w(v589, v633, splat64(0u64 as u64));
																																																							v609 = v634;
																																																							break 'b122;
																																																						} else {
																																																							v609 = splat64(0u64 as u64);
																																																							break 'b122;
																																																						}
																																																					}
																																																					v610 = bsl_w(v565, v609, v581);
																																																					v593 = v610;
																																																					break 'b119;
																																																				} else {
																																																					v593 = v581;
																																																					break 'b119;
																																																				}
																																																			}
																																																			v594 = bsl_w(v549, v593, splat64(0u64 as u64));
																																																			v569 = v594;
																																																			break 'b113;
																																																		} else {
																																																			v569 = splat64(0u64 as u64);
																																																			break 'b113;
																																																		}
																																																	}
																																																	v570 = bsl_w(v525, v569, v541);
																																																	v553 = v570;
																																																	break 'b110;
																																																} else {
																																																	v553 = v541;
																																																	break 'b110;
																																																}
																																															}
																																															v554 = bsl_w(v509, v553, splat64(0u64 as u64));
																																															v529 = v554;
																																															break 'b104;
																																														} else {
																																															v529 = splat64(0u64 as u64);
																																															break 'b104;
																																														}
																																													}
																																													v530 = bsl_w(v485, v529, v501);
																																													v513 = v530;
																																													break 'b101;
																																												} else {
																																													v513 = v501;
																																													break 'b101;
																																												}
																																											}
																																											v514 = bsl_w(v469, v513, splat64(0u64 as u64));
																																											v489 = v514;
																																											break 'b95;
																																										} else {
																																											v489 = splat64(0u64 as u64);
																																											break 'b95;
																																										}
																																									}
																																									v490 = bsl_w(v445, v489, v461);
																																									v473 = v490;
																																									break 'b92;
																																								} else {
																																									v473 = v461;
																																									break 'b92;
																																								}
																																							}
																																							v474 = bsl_w(v429, v473, splat64(0u64 as u64));
																																							v449 = v474;
																																							break 'b86;
																																						} else {
																																							v449 = splat64(0u64 as u64);
																																							break 'b86;
																																						}
																																					}
																																					v450 = bsl_w(v405, v449, v421);
																																					v433 = v450;
																																					break 'b83;
																																				} else {
																																					v433 = v421;
																																					break 'b83;
																																				}
																																			}
																																			v434 = bsl_w(v389, v433, splat64(0u64 as u64));
																																			v409 = v434;
																																			break 'b77;
																																		} else {
																																			v409 = splat64(0u64 as u64);
																																			break 'b77;
																																		}
																																	}
																																	v410 = bsl_w(v365, v409, v381);
																																	v393 = v410;
																																	break 'b74;
																																} else {
																																	v393 = v381;
																																	break 'b74;
																																}
																															}
																															v394 = bsl_w(v349, v393, splat64(0u64 as u64));
																															v369 = v394;
																															break 'b68;
																														} else {
																															v369 = splat64(0u64 as u64);
																															break 'b68;
																														}
																													}
																													v370 = bsl_w(v325, v369, v341);
																													v353 = v370;
																													break 'b65;
																												} else {
																													v353 = v341;
																													break 'b65;
																												}
																											}
																											v354 = bsl_w(v309, v353, splat64(0u64 as u64));
																											v329 = v354;
																											break 'b59;
																										} else {
																											v329 = splat64(0u64 as u64);
																											break 'b59;
																										}
																									}
																									v330 = bsl_w(v285, v329, v301);
																									v313 = v330;
																									break 'b56;
																								} else {
																									v313 = v301;
																									break 'b56;
																								}
																							}
																							v314 = bsl_w(v269, v313, splat64(0u64 as u64));
																							v289 = v314;
																							break 'b50;
																						} else {
																							v289 = splat64(0u64 as u64);
																							break 'b50;
																						}
																					}
																					v290 = bsl_w(v245, v289, v261);
																					v273 = v290;
																					break 'b47;
																				} else {
																					v273 = v261;
																					break 'b47;
																				}
																			}
																			v274 = bsl_w(v229, v273, splat64(0u64 as u64));
																			v249 = v274;
																			break 'b41;
																		} else {
																			v249 = splat64(0u64 as u64);
																			break 'b41;
																		}
																	}
																	v250 = bsl_w(v205, v249, v221);
																	v233 = v250;
																	break 'b38;
																} else {
																	v233 = v221;
																	break 'b38;
																}
															}
															v234 = bsl_w(v189, v233, splat64(0u64 as u64));
															v209 = v234;
															break 'b32;
														} else {
															v209 = splat64(0u64 as u64);
															break 'b32;
														}
													}
													v210 = bsl_w(v165, v209, v181);
													v193 = v210;
													break 'b29;
												} else {
													v193 = v181;
													break 'b29;
												}
											}
											v194 = bsl_w(v149, v193, splat64(0u64 as u64));
											v169 = v194;
											break 'b23;
										} else {
											v169 = splat64(0u64 as u64);
											break 'b23;
										}
									}
									v170 = bsl_w(v125, v169, v141);
									v153 = v170;
									break 'b20;
								} else {
									v153 = v141;
									break 'b20;
								}
							}
							v154 = bsl_w(v104, v153, splat64(0u64 as u64));
							v129 = v154;
							break 'b14;
						} else {
							v129 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					v130 = bsl_w(v81, v129, v96);
					v108 = v130;
					break 'b11;
				} else {
					v108 = v96;
					break 'b11;
				}
			}
			v109 = lda_u64(v74, v67);
			v114 = bsl_w(v67, add64(add64(v108, cat_w((lo::<2, 4>(v109)), R([vdupq_n_u32(0); 2]))), splat64(320u64 as u64)), splat64(0u64 as u64));
			v85 = v114;
			break 'b5;
		} else {
			v85 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v85;
}

/// `consolidate_encwords_items`'s chunk of every lane.
pub(super) unsafe fn i724f56a01e9255f8(cx: Cx) {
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
	i3326629f4b2e6a54(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_key_col`, called.
pub(super) unsafe fn i7264ee5ec439bb26(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v14: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = false;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v14);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v38, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v38, v37);
										break 'b17;
									}
								} else {
									(v67, v68) = (v38, v37);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v68, v67);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v14, v13);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `clif_f16_number`, called.
pub(super) unsafe fn i7277ad11ecad6da1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ida08f98a584afc66(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `house_header_inner`, called.
pub(super) unsafe fn i72bedcda0f14602b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v151: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v36, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v36, v131);
		v133 = bic_r(v36, v132);
		v134 = any(&v133);
		if v134 {
			v146 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v146);
			ibca5d2225b8f8e18(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v147, v103.wrapping_add(16u64), 16u32);
			v151 = (((v103.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v151.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v157 = v100.wrapping_add(8u64);
				v158 = (((v157 as u64)) as *const u32).read_unaligned();
				v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v158);
				(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v162 = (((v157 as u64)) as *const u32).read_unaligned();
				v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v162);
				(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v166 = (((v157 as u64)) as *const u32).read_unaligned();
				v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v166);
				(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v170 = (((v157 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v170);
				(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v174 = (((v157 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v174);
				(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v157 as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v178);
				(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v157 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v182);
				(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v157 as u64)) as *const u32).read_unaligned();
				v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v186);
				(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v157 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v190);
				(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v194 = (((v157 as u64)) as *const u32).read_unaligned();
				v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v194);
				(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v198 = (((v157 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v198);
				(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v157 as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v202);
				(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v157 as u64)) as *const u32).read_unaligned();
				v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v206);
				(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v210 = (((v157 as u64)) as *const u32).read_unaligned();
				v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v210);
				(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v214 = (((v157 as u64)) as *const u32).read_unaligned();
				v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v214);
				(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v157 as u64)) as *const u32).read_unaligned();
				v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v218);
				(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v157 as u64)) as *const u32).read_unaligned();
				v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v222);
				(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v157 as u64)) as *const u32).read_unaligned();
				v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v226);
				(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v157 as u64)) as *const u32).read_unaligned();
				v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v230);
				(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v157 as u64)) as *const u32).read_unaligned();
				v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v234);
				(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v157 as u64)) as *const u32).read_unaligned();
				v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v238);
				(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v157 as u64)) as *const u32).read_unaligned();
				v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v242);
				(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v157 as u64)) as *const u32).read_unaligned();
				v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v246);
				(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v157 as u64)) as *const u32).read_unaligned();
				v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v250);
				(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v157 as u64)) as *const u32).read_unaligned();
				v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v254);
				(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v157 as u64)) as *const u32).read_unaligned();
				v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v258);
				(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v157 as u64)) as *const u32).read_unaligned();
				v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v262);
				(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v157 as u64)) as *const u32).read_unaligned();
				v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v266);
				(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v157 as u64)) as *const u32).read_unaligned();
				v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v270);
				(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v157 as u64)) as *const u32).read_unaligned();
				v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v274);
				(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v157 as u64)) as *const u32).read_unaligned();
				v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v278);
				(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v157 as u64)) as *const u32).read_unaligned();
				v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v282);
				(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v157 as u64)) as *const u32).read_unaligned();
				v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v286);
				v288 = (((v86 as u64)) as *const u64).read_unaligned();
				v289 = (((v157 as u64)) as *const u32).read_unaligned();
				v290 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v288, v289);
				v292 = (((v290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v287, v292);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `span_set`, called.
pub(super) unsafe fn i72eb74a75d520862(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v0)] as u32));
	return ;
}

/// `sw_of`, called.
pub(super) unsafe fn i7329f8ee1269d304(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) {
	let mut v9: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	v9 = k;
	v28 = fla((cx.fp as u64).wrapping_add(7168), 104);
	{ let i = words2(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10496), 216);
	v31 = fla((cx.fp as u64).wrapping_add(17408), 216);
	i449e386843d53b48(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
	v33 = fla((cx.fp as u64).wrapping_add(44544), 216);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(44544), &v9, 216);
	cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(17408), &v9, 216);
	v37 = lda_u32(add64(a1, splat64(204u64 as u64)), v9);
	v38 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 216);
	v39 = fla((cx.fp as u64).wrapping_add(10504), 216);
	v40 = ld_u32(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 216);
	v42 = mul_r(add_r(v38, v40), a2);
	v43 = (!63u32);
	v45 = ((383u32 & v43)).wrapping_add(4194304u32);
	v48 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v37, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v49 = fla((cx.fp as u64).wrapping_add(7176), 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v45 as u32), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v54 = and_r(add_r(add_r(splat(v45 as u32), mul_r(splat(8u32 as u32), v37)), splat(63u32 as u32)), splat(v43 as u32));
	v55 = fla((cx.fp as u64).wrapping_add(7180), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v54, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v61 = and_r(add_r(add_r(v54, mul_r(splat(8u32 as u32), add_r(v48, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v43 as u32));
	v62 = fla((cx.fp as u64).wrapping_add(7184), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v61, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v70 = and_r(add_r(add_r(v61, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v43 as u32));
	v71 = fla((cx.fp as u64).wrapping_add(7188), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v70, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v76 = and_r(add_r(add_r(v70, mul_r(splat(8u32 as u32), v42)), splat(63u32 as u32)), splat(v43 as u32));
	v77 = fla((cx.fp as u64).wrapping_add(7192), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v76, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v79 = mul_r(splat(4u32 as u32), v42);
	v82 = and_r(add_r(add_r(v76, v79), splat(63u32 as u32)), splat(v43 as u32));
	v83 = fla((cx.fp as u64).wrapping_add(7196), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v82, |j| (((cx.fp as u64).wrapping_add(7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v82, v79), splat(63u32 as u32)), splat(v43 as u32));
	v88 = fla((cx.fp as u64).wrapping_add(7232), 104);
	{ let i = words2(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64).wrapping_add(7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(7236), 104);
	v91 = add64(a1, splat64(184u64 as u64));
	v92 = lda_u64(v91, v9);
	v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v94, |j| (((cx.fp as u64).wrapping_add(7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v96 = fla((cx.fp as u64).wrapping_add(7240), 104);
	v97 = lda_u64(v91, v9);
	v99 = lda_u32(add64(v97, splat64(12u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v99, |j| (((cx.fp as u64).wrapping_add(7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla((cx.fp as u64).wrapping_add(7244), 104);
	v102 = fla((cx.fp as u64).wrapping_add(10508), 216);
	v103 = ld_u32(((cx.fp as u64).wrapping_add(10508)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v103, |j| (((cx.fp as u64).wrapping_add(7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v105 = fla((cx.fp as u64).wrapping_add(7248), 104);
	v106 = ld_u32(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v106, |j| (((cx.fp as u64).wrapping_add(7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v108 = fla((cx.fp as u64).wrapping_add(7252), 104);
	v109 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v109, |j| (((cx.fp as u64).wrapping_add(7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v111 = fla((cx.fp as u64).wrapping_add(7256), 104);
	v112 = add_r(a2, splat(128u32 as u32));
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v112, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla((cx.fp as u64).wrapping_add(7260), 104);
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla((cx.fp as u64).wrapping_add(7264), 104);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v122 = ceq_r(v120, splat(2u32 as u32));
	v123 = bic_r(v9, v122);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v123, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v129 = fla((cx.fp as u64).wrapping_add(7268), 104);
	v130 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v132 = ceq_r(v130, splat(0u32 as u32));
	v133 = bic_r(v9, v132);
	v134 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v135 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v133, add_r(v134, mul_r(splat(2u32 as u32), v135)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v142 = ceq_r(v140, splat(2u32 as u32));
	v143 = and_r(v9, v142);
	v144 = bic_r(v9, v142);
	v145 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v146 = mul_r(splat(2u32 as u32), v145);
	v147 = ld_u32(((cx.fp as u64).wrapping_add(7264)) as *const u8, iota(0), 104);
	v148 = mul_r(v146, v147);
	v149 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v150 = mul_r(splat(4u32 as u32), v149);
	v151 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v154 = bsl_r(v144, add_r(v150, mul_r(splat(6u32 as u32), v151)), v148);
	v155 = fla((cx.fp as u64).wrapping_add(7204), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64).wrapping_add(7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v157 = ld_u32(((cx.fp as u64).wrapping_add(7268)) as *const u8, iota(0), 104);
	v158 = mul_r(splat(384u32 as u32), v157);
	v159 = ld_u32(((cx.fp as u64).wrapping_add(7256)) as *const u8, iota(0), 104);
	v163 = and_r(add_r(add_r(v87, mul_r(v158, v159)), splat(63u32 as u32)), splat(v43 as u32));
	v164 = fla((cx.fp as u64).wrapping_add(7208), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v163, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v166 = ld_u32(((cx.fp as u64).wrapping_add(7268)) as *const u8, iota(0), 104);
	v167 = mul_r(splat(768u32 as u32), v166);
	v168 = ld_u32(((cx.fp as u64).wrapping_add(7264)) as *const u8, iota(0), 104);
	v172 = and_r(add_r(add_r(v163, mul_r(v167, v168)), splat(63u32 as u32)), splat(v43 as u32));
	v173 = fla((cx.fp as u64).wrapping_add(7212), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v172, |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v175 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v176 = mul_r(splat(128u32 as u32), v175);
	v177 = ld_u32(((cx.fp as u64).wrapping_add(7260)) as *const u8, iota(0), 104);
	v181 = and_r(add_r(add_r(v172, mul_r(v176, v177)), splat(63u32 as u32)), splat(v43 as u32));
	v182 = fla((cx.fp as u64).wrapping_add(7216), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v181, |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v184 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v188 = and_r(add_r(add_r(v181, mul_r(splat(256u32 as u32), v184)), splat(63u32 as u32)), splat(v43 as u32));
	v189 = fla((cx.fp as u64).wrapping_add(7220), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v188, |j| (((cx.fp as u64).wrapping_add(7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v191 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	v192 = mul_r(splat(4u32 as u32), v191);
	v197 = and_r(add_r(add_r(v188, mul_r(v192, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v43 as u32));
	v198 = fla((cx.fp as u64).wrapping_add(7224), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v197, |j| (((cx.fp as u64).wrapping_add(7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v200 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	v205 = and_r(add_r(add_r(v197, mul_r(mul_r(splat(8u32 as u32), v200), a2)), splat(63u32 as u32)), splat(v43 as u32));
	v206 = fla((cx.fp as u64).wrapping_add(7228), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v205, |j| (((cx.fp as u64).wrapping_add(7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v208 = add_r(v205, splat(64u32 as u32));
	v212 = and_r(add_r(add_r(v208, mul_r(splat(32u32 as u32), v154)), splat(63u32 as u32)), splat(v43 as u32));
	v213 = fla((cx.fp as u64).wrapping_add(7200), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v212, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v215 = fla((cx.fp as u64).wrapping_add(25600), 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(7168), &v9, 104);
	return ;
}

/// `consolidate_stats_items`'s chunk of every lane.
pub(super) unsafe fn i739e0102294b4bb9(cx: Cx) {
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
	ia0aa523aff1c1c9d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

