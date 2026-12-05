//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `delta_work`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i389e0250aa7e1628(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v24: R<1>;
	let mut v27: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v109: R<2>;
	let mut v114: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v130: R<2>;
	let mut v142: bool;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v154: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v170: R<2>;
	let mut v182: bool;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v194: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v210: R<2>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v234: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v250: R<2>;
	let mut v262: bool;
	let mut v264: R<2>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v289: R<2>;
	let mut v274: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v290: R<2>;
	let mut v302: bool;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v329: R<2>;
	let mut v314: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v330: R<2>;
	let mut v342: bool;
	let mut v344: R<2>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<2>;
	let mut v354: R<2>;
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
	let mut v399: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v409: R<2>;
	let mut v394: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v410: R<2>;
	let mut v422: bool;
	let mut v424: R<2>;
	let mut v426: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v449: R<2>;
	let mut v434: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<1>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v450: R<2>;
	let mut v462: bool;
	let mut v464: R<2>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v489: R<2>;
	let mut v474: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v496: R<1>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v490: R<2>;
	let mut v502: bool;
	let mut v504: R<2>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v518: R<1>;
	let mut v519: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v529: R<2>;
	let mut v514: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<1>;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v530: R<2>;
	let mut v542: bool;
	let mut v544: R<2>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v558: R<1>;
	let mut v559: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v569: R<2>;
	let mut v554: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v570: R<2>;
	let mut v582: bool;
	let mut v584: R<2>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v598: R<1>;
	let mut v599: R<2>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v609: R<2>;
	let mut v594: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v616: R<1>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v610: R<2>;
	let mut v622: bool;
	let mut v624: R<2>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v638: R<1>;
	let mut v639: R<2>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v649: R<2>;
	let mut v634: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v656: R<1>;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v650: R<2>;
	let mut v662: bool;
	let mut v664: R<2>;
	let mut v666: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: bool;
	let mut v673: R<2>;
	let mut v676: R<2>;
	let mut v678: R<1>;
	let mut v679: R<2>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v689: R<2>;
	let mut v674: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v696: R<1>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v690: R<2>;
	let mut v702: bool;
	let mut v704: R<2>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v718: R<1>;
	let mut v719: R<2>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v729: R<2>;
	let mut v714: R<2>;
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
	let mut v759: R<2>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v769: R<2>;
	let mut v754: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v776: R<1>;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v770: R<2>;
	let mut v782: bool;
	let mut v784: R<2>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: bool;
	let mut v793: R<2>;
	let mut v796: R<2>;
	let mut v798: R<1>;
	let mut v799: R<2>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v809: R<2>;
	let mut v794: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<1>;
	let mut v818: R<2>;
	let mut v821: R<2>;
	let mut v810: R<2>;
	let mut v822: bool;
	let mut v824: R<2>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v833: R<2>;
	let mut v836: R<2>;
	let mut v838: R<1>;
	let mut v839: R<2>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v849: R<2>;
	let mut v834: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v856: R<1>;
	let mut v858: R<2>;
	let mut v861: R<2>;
	let mut v850: R<2>;
	let mut v862: bool;
	let mut v864: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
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
				v79 = ceq_r(v73, (lo::<1, 2>(shr64(v75, (32u64 as u32) % 64))));
				v80 = and_r(v67, v79);
				v81 = bic_r(v67, v79);
				v82 = any(&v80);
				if v82 {
					v88 = lda_u64(add64(a0, splat64(8u64 as u64)), v80);
					v89 = lda_u64(v70, v80);
					v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v80);
					v93 = sub64(v88, cat_w(v91, R([vdupq_n_u32(0); 1])));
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
								v123 = ceq_r(v118, (lo::<1, 2>(shr64(v119, (32u64 as u32) % 64))));
								v124 = and_r(v104, v123);
								v125 = bic_r(v104, v123);
								v126 = any(&v124);
								if v126 {
									v133 = lda_u64(add64(a0, splat64(16u64 as u64)), v124);
									v134 = lda_u64(v70, v124);
									v136 = lda_u32(add64(v134, splat64(12u64 as u64)), v124);
									v138 = sub64(v133, cat_w(v136, R([vdupq_n_u32(0); 1])));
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
												v163 = ceq_r(v158, (lo::<1, 2>(shr64(v159, (32u64 as u32) % 64))));
												v164 = and_r(v149, v163);
												v165 = bic_r(v149, v163);
												v166 = any(&v164);
												if v166 {
													v173 = lda_u64(add64(a0, splat64(24u64 as u64)), v164);
													v174 = lda_u64(v70, v164);
													v176 = lda_u32(add64(v174, splat64(20u64 as u64)), v164);
													v178 = sub64(v173, cat_w(v176, R([vdupq_n_u32(0); 1])));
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
																v203 = ceq_r(v198, (lo::<1, 2>(shr64(v199, (32u64 as u32) % 64))));
																v204 = and_r(v189, v203);
																v205 = bic_r(v189, v203);
																v206 = any(&v204);
																if v206 {
																	v213 = lda_u64(add64(a0, splat64(32u64 as u64)), v204);
																	v214 = lda_u64(v70, v204);
																	v216 = lda_u32(add64(v214, splat64(28u64 as u64)), v204);
																	v218 = sub64(v213, cat_w(v216, R([vdupq_n_u32(0); 1])));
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
																				v243 = ceq_r(v238, (lo::<1, 2>(shr64(v239, (32u64 as u32) % 64))));
																				v244 = and_r(v229, v243);
																				v245 = bic_r(v229, v243);
																				v246 = any(&v244);
																				if v246 {
																					v253 = lda_u64(add64(a0, splat64(40u64 as u64)), v244);
																					v254 = lda_u64(v70, v244);
																					v256 = lda_u32(add64(v254, splat64(36u64 as u64)), v244);
																					v258 = sub64(v253, cat_w(v256, R([vdupq_n_u32(0); 1])));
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
																								v283 = ceq_r(v278, (lo::<1, 2>(shr64(v279, (32u64 as u32) % 64))));
																								v284 = and_r(v269, v283);
																								v285 = bic_r(v269, v283);
																								v286 = any(&v284);
																								if v286 {
																									v293 = lda_u64(add64(a0, splat64(48u64 as u64)), v284);
																									v294 = lda_u64(v70, v284);
																									v296 = lda_u32(add64(v294, splat64(44u64 as u64)), v284);
																									v298 = sub64(v293, cat_w(v296, R([vdupq_n_u32(0); 1])));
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
																												v323 = ceq_r(v318, (lo::<1, 2>(shr64(v319, (32u64 as u32) % 64))));
																												v324 = and_r(v309, v323);
																												v325 = bic_r(v309, v323);
																												v326 = any(&v324);
																												if v326 {
																													v333 = lda_u64(add64(a0, splat64(56u64 as u64)), v324);
																													v334 = lda_u64(v70, v324);
																													v336 = lda_u32(add64(v334, splat64(52u64 as u64)), v324);
																													v338 = sub64(v333, cat_w(v336, R([vdupq_n_u32(0); 1])));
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
																																v363 = ceq_r(v358, (lo::<1, 2>(shr64(v359, (32u64 as u32) % 64))));
																																v364 = and_r(v349, v363);
																																v365 = bic_r(v349, v363);
																																v366 = any(&v364);
																																if v366 {
																																	v373 = lda_u64(add64(a0, splat64(64u64 as u64)), v364);
																																	v374 = lda_u64(v70, v364);
																																	v376 = lda_u32(add64(v374, splat64(60u64 as u64)), v364);
																																	v378 = sub64(v373, cat_w(v376, R([vdupq_n_u32(0); 1])));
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
																																				v403 = ceq_r(v398, (lo::<1, 2>(shr64(v399, (32u64 as u32) % 64))));
																																				v404 = and_r(v389, v403);
																																				v405 = bic_r(v389, v403);
																																				v406 = any(&v404);
																																				if v406 {
																																					v413 = lda_u64(add64(a0, splat64(72u64 as u64)), v404);
																																					v414 = lda_u64(v70, v404);
																																					v416 = lda_u32(add64(v414, splat64(68u64 as u64)), v404);
																																					v418 = sub64(v413, cat_w(v416, R([vdupq_n_u32(0); 1])));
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
																																								v443 = ceq_r(v438, (lo::<1, 2>(shr64(v439, (32u64 as u32) % 64))));
																																								v444 = and_r(v429, v443);
																																								v445 = bic_r(v429, v443);
																																								v446 = any(&v444);
																																								if v446 {
																																									v453 = lda_u64(add64(a0, splat64(80u64 as u64)), v444);
																																									v454 = lda_u64(v70, v444);
																																									v456 = lda_u32(add64(v454, splat64(76u64 as u64)), v444);
																																									v458 = sub64(v453, cat_w(v456, R([vdupq_n_u32(0); 1])));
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
																																												v483 = ceq_r(v478, (lo::<1, 2>(shr64(v479, (32u64 as u32) % 64))));
																																												v484 = and_r(v469, v483);
																																												v485 = bic_r(v469, v483);
																																												v486 = any(&v484);
																																												if v486 {
																																													v493 = lda_u64(add64(a0, splat64(88u64 as u64)), v484);
																																													v494 = lda_u64(v70, v484);
																																													v496 = lda_u32(add64(v494, splat64(84u64 as u64)), v484);
																																													v498 = sub64(v493, cat_w(v496, R([vdupq_n_u32(0); 1])));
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
																																																v523 = ceq_r(v518, (lo::<1, 2>(shr64(v519, (32u64 as u32) % 64))));
																																																v524 = and_r(v509, v523);
																																																v525 = bic_r(v509, v523);
																																																v526 = any(&v524);
																																																if v526 {
																																																	v533 = lda_u64(add64(a0, splat64(96u64 as u64)), v524);
																																																	v534 = lda_u64(v70, v524);
																																																	v536 = lda_u32(add64(v534, splat64(92u64 as u64)), v524);
																																																	v538 = sub64(v533, cat_w(v536, R([vdupq_n_u32(0); 1])));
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
																																																				v563 = ceq_r(v558, (lo::<1, 2>(shr64(v559, (32u64 as u32) % 64))));
																																																				v564 = and_r(v549, v563);
																																																				v565 = bic_r(v549, v563);
																																																				v566 = any(&v564);
																																																				if v566 {
																																																					v573 = lda_u64(add64(a0, splat64(104u64 as u64)), v564);
																																																					v574 = lda_u64(v70, v564);
																																																					v576 = lda_u32(add64(v574, splat64(100u64 as u64)), v564);
																																																					v578 = sub64(v573, cat_w(v576, R([vdupq_n_u32(0); 1])));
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
																																																								v603 = ceq_r(v598, (lo::<1, 2>(shr64(v599, (32u64 as u32) % 64))));
																																																								v604 = and_r(v589, v603);
																																																								v605 = bic_r(v589, v603);
																																																								v606 = any(&v604);
																																																								if v606 {
																																																									v613 = lda_u64(add64(a0, splat64(112u64 as u64)), v604);
																																																									v614 = lda_u64(v70, v604);
																																																									v616 = lda_u32(add64(v614, splat64(108u64 as u64)), v604);
																																																									v618 = sub64(v613, cat_w(v616, R([vdupq_n_u32(0); 1])));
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
																																																												v643 = ceq_r(v638, (lo::<1, 2>(shr64(v639, (32u64 as u32) % 64))));
																																																												v644 = and_r(v629, v643);
																																																												v645 = bic_r(v629, v643);
																																																												v646 = any(&v644);
																																																												if v646 {
																																																													v653 = lda_u64(add64(a0, splat64(120u64 as u64)), v644);
																																																													v654 = lda_u64(v70, v644);
																																																													v656 = lda_u32(add64(v654, splat64(116u64 as u64)), v644);
																																																													v658 = sub64(v653, cat_w(v656, R([vdupq_n_u32(0); 1])));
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
																																																																v683 = ceq_r(v678, (lo::<1, 2>(shr64(v679, (32u64 as u32) % 64))));
																																																																v684 = and_r(v669, v683);
																																																																v685 = bic_r(v669, v683);
																																																																v686 = any(&v684);
																																																																if v686 {
																																																																	v693 = lda_u64(add64(a0, splat64(128u64 as u64)), v684);
																																																																	v694 = lda_u64(v70, v684);
																																																																	v696 = lda_u32(add64(v694, splat64(124u64 as u64)), v684);
																																																																	v698 = sub64(v693, cat_w(v696, R([vdupq_n_u32(0); 1])));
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
																																																																				v723 = ceq_r(v718, (lo::<1, 2>(shr64(v719, (32u64 as u32) % 64))));
																																																																				v724 = and_r(v709, v723);
																																																																				v725 = bic_r(v709, v723);
																																																																				v726 = any(&v724);
																																																																				if v726 {
																																																																					v733 = lda_u64(add64(a0, splat64(136u64 as u64)), v724);
																																																																					v734 = lda_u64(v70, v724);
																																																																					v736 = lda_u32(add64(v734, splat64(132u64 as u64)), v724);
																																																																					v738 = sub64(v733, cat_w(v736, R([vdupq_n_u32(0); 1])));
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
																																																																								v763 = ceq_r(v758, (lo::<1, 2>(shr64(v759, (32u64 as u32) % 64))));
																																																																								v764 = and_r(v749, v763);
																																																																								v765 = bic_r(v749, v763);
																																																																								v766 = any(&v764);
																																																																								if v766 {
																																																																									v773 = lda_u64(add64(a0, splat64(144u64 as u64)), v764);
																																																																									v774 = lda_u64(v70, v764);
																																																																									v776 = lda_u32(add64(v774, splat64(140u64 as u64)), v764);
																																																																									v778 = sub64(v773, cat_w(v776, R([vdupq_n_u32(0); 1])));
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
																																																																												v803 = ceq_r(v798, (lo::<1, 2>(shr64(v799, (32u64 as u32) % 64))));
																																																																												v804 = and_r(v789, v803);
																																																																												v805 = bic_r(v789, v803);
																																																																												v806 = any(&v804);
																																																																												if v806 {
																																																																													v813 = lda_u64(add64(a0, splat64(152u64 as u64)), v804);
																																																																													v814 = lda_u64(v70, v804);
																																																																													v816 = lda_u32(add64(v814, splat64(148u64 as u64)), v804);
																																																																													v818 = sub64(v813, cat_w(v816, R([vdupq_n_u32(0); 1])));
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
																																																																																v843 = ceq_r(v838, (lo::<1, 2>(shr64(v839, (32u64 as u32) % 64))));
																																																																																v844 = and_r(v829, v843);
																																																																																v845 = bic_r(v829, v843);
																																																																																v846 = any(&v844);
																																																																																if v846 {
																																																																																	v853 = lda_u64(add64(a0, splat64(160u64 as u64)), v844);
																																																																																	v854 = lda_u64(v70, v844);
																																																																																	v856 = lda_u32(add64(v854, splat64(156u64 as u64)), v844);
																																																																																	v858 = sub64(v853, cat_w(v856, R([vdupq_n_u32(0); 1])));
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
			v114 = bsl_w(v67, add64(add64(v108, cat_w((lo::<1, 2>(v109)), R([vdupq_n_u32(0); 1]))), splat64(320u64 as u64)), splat64(0u64 as u64));
			v85 = v114;
			break 'b5;
		} else {
			v85 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v85;
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38aba116575d3a8a(cx: Cx) {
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
	idfc87103a138f9a8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38fffaca92f301ee(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: i64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v167: bool;
	let mut v157: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v169: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v197: bool;
	let mut v322: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v414: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v32 = add64(a0, splat64(328u64 as u64));
	v33 = lda_u32(v32, v6);
	v34 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = lda_u32(v32, v6);
	v36 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v37 = add64(a0, splat64(240u64 as u64));
	v39 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v40 = ib27d92629dfca078(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v37, v39, v34);
	v42 = ceq_r(v40, splat(0u32 as u32));
	v43 = and_r(v6, v42);
	v44 = bic_r(v6, v43);
	v45 = any(&v44);
	if v45 {
		'b5: {
			v47 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v49 = lda_u32(add64(a0, splat64(312u64 as u64)), v44);
			v51 = ceq_r(v49, splat(2u32 as u32));
			v52 = bic_r(v44, v51);
			v53 = mul_r(v36, splat(128u32 as u32));
			v55 = bsl_r(v52, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v56 = fla((cx.fp as u64).wrapping_add(13312), 32);
			i0457c9f18528740b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, v37, v34, 0u32, v55);
			v58 = fla((cx.fp as u64).wrapping_add(41984), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v44, 32);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v44, 32);
			v61 = fla((cx.fp as u64).wrapping_add(12304), 32);
			v62 = ld_u32(((cx.fp as u64).wrapping_add(12304)) as *const u8, iota(0), 32);
			v63 = sub_r(v53, v62);
			v64 = fla((cx.fp as u64).wrapping_add(12308), 32);
			v65 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v66 = add_r(v63, splat(128u32 as u32));
			v68 = clt_r(v65, v66);
			v69 = bic_r(v44, v68);
			v70 = bsl_r(v69, v66, v65);
			v71 = ceq_r(v40, splat(6u32 as u32));
			v72 = i580426cd77c9eec2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, 0u32);
			v73 = ibbaf8120b04a5d6d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, 0u32, v71);
			v74 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v76 = i08878b28e5aa1b8c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v74, splat(1u32 as u32)));
			v77 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v79 = i3c88397b9ca963a9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v77, splat(1u32 as u32)), v71);
			v80 = cgt_r(v63, splat(0u32 as u32));
			v81 = v80;
			v82 = and_r(v44, v81);
			v83 = bic_r(v44, v81);
			v84 = any(&v82);
			if v84 {
				v88 = i08878b28e5aa1b8c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v82, a0, v47, sub_r(v63, splat(1u32 as u32)));
				v91 = v88;
				break 'b5;
			} else {
				v91 = splat64(v19 as u64);
				break 'b5;
			}
		}
		'b8: {
			v92 = bsl_w(v83, splat64((0i64 as i64) as u64), v91);
			if v84 {
				v95 = i3c88397b9ca963a9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v82, a0, v47, sub_r(v63, splat(1u32 as u32)), v71);
				v98 = v95;
				break 'b8;
			} else {
				v98 = splat64(v19 as u64);
				break 'b8;
			}
		}
		v99 = bsl_w(v83, splat64((0i64 as i64) as u64), v98);
		(v101, v102) = (v44, splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v103 = any(&v101);
				if v103 {
					v106 = clt_r(v102, v40);
					v107 = and_r(v101, v106);
					v108 = any(&v107);
					if v108 {
						v111 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v112 = cat_w(v102, R([vdupq_n_u32(0); 1]));
						v113 = mul64(v112, splat64(8u64 as u64));
						v114 = add64(v111, v113);
						v115 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v72, v73);
						sta_u64(v114, v107, v115);
						v117 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v118 = add64(v117, v113);
						v119 = lda_u64(v114, v107);
						v120 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v76, v79);
						v121 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
						v122 = i41f5fe75f1e658c1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v119, v120, v121);
						sta_u64(v118, v107, v122);
						v124 = fla((cx.fp as u64).wrapping_add(18176), 48);
						sta_u64(add64(v124, v113), v107, splat64((9223372036854775807i64 as i64) as u64));
						v127 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v128 = add64(v127, v113);
						v129 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v128, v107, splat64(v129 as u64));
						v131 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v132 = add64(v131, v113);
						v133 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v92, v99);
						sta_u64(v132, v107, v133);
						v135 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v136 = add64(v135, v113);
						sta_u64(v136, v107, splat64(((!0u64)) as u64));
						v139 = fla((cx.fp as u64).wrapping_add(25856), 48);
						sta_u64(add64(v139, v113), v107, splat64((9223372036854775807i64 as i64) as u64));
						v142 = fla((cx.fp as u64).wrapping_add(24320), 48);
						sta_u64(add64(v142, v113), v107, splat64(0u64 as u64));
						v145 = fla((cx.fp as u64).wrapping_add(27392), 48);
						sta_u64(add64(v145, v113), v107, splat64(v129 as u64));
						v148 = fla((cx.fp as u64).wrapping_add(28928), 24);
						sta_u32(add64(v148, mul64(v112, splat64(4u64 as u64))), v107, splat(0u32 as u32));
						v152 = bic_r(v107, v43);
						v153 = any(&v152);
						if v153 {
							v157 = bsl_r(v152, add_r(v102, splat(1u32 as u32)), v102);
							(v101, v102) = (v152, v157);
							continue 'l9;
						} else {
							(v160, v161, v162, v163, v164, v165, v166) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
							break 'b14;
						}
					} else {
						(v160, v161, v162, v163, v164, v165, v166) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
						break 'b14;
					}
				} else {
					(v160, v161, v162, v163, v164, v165, v166) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
					break 'b14;
				}
			}
			'l14: loop {
				'b21: {
					v167 = any(&v160);
					if v167 {
						v172 = clt_r(v161, v70);
						v173 = and_r(v160, v172);
						v174 = any(&v173);
						if v174 {
							v177 = i08878b28e5aa1b8c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v47, v161);
							v178 = i3c88397b9ca963a9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v47, v161, v71);
							v179 = v177;
							v182 = sub64(v179, v178);
							v183 = eor_r(v177, v178);
							v189 = bsl_r(v173, orr_r(v162, and_r(v71, lt64s(and_r(v183, eor_r(v177, v182)), splat64((0i64 as i64) as u64)))), v162);
							(v192, v193, v194, v195, v196) = (v173, splat(0u32 as u32), v164, v165, v166);
							'l22: loop {
								'b30: {
									v197 = any(&v192);
									if v197 {
										v207 = clt_r(v193, v40);
										v208 = and_r(v192, v207);
										v209 = any(&v208);
										if v209 {
											v212 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v208, v193, v177, v178);
											v213 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v214 = cat_w(v193, R([vdupq_n_u32(0); 1]));
											v215 = mul64(v214, splat64(8u64 as u64));
											v216 = add64(v213, v215);
											v217 = lda_u64(v216, v208);
											v219 = lt64s(v212, v217);
											v220 = and_r(v208, v219);
											v221 = bic_r(v208, v219);
											v222 = bsl_w(v220, v212, v194);
											v223 = lda_u64(v216, v221);
											v224 = bsl_w(v221, v223, v222);
											sta_u64(v216, v208, v224);
											v226 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v227 = add64(v226, v215);
											v228 = lda_u64(v227, v208);
											v230 = lt64s(v228, v212);
											v231 = and_r(v208, v230);
											v232 = bic_r(v208, v230);
											v233 = bsl_w(v231, v212, v195);
											v234 = lda_u64(v227, v232);
											v235 = bsl_w(v232, v234, v233);
											sta_u64(v227, v208, v235);
											v237 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v239 = add64(v237, mul64(v214, splat64(4u64 as u64)));
											v240 = ceq_r(v163, R([vdupq_n_u32(0); 1]));
											v241 = v240;
											v242 = bic_r(v208, v241);
											v243 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v244 = add64(v243, v215);
											v245 = lda_u64(v244, v242);
											v248 = orr_r(v240, ne64(v212, v245));
											v249 = and_r(v208, v248);
											v250 = bic_r(v208, v248);
											v252 = bsl_r(v250, splat(0u32 as u32), bsl_r(v249, splat(1u32 as u32), v196));
											v253 = lda_u32(v239, v208);
											sta_u32(v239, v208, add_r(v253, v252));
											sta_u64(v244, v208, v212);
											v257 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v258 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v260 = lda_u64(add64(v258, v215), v208);
											v261 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v263 = lda_u64(add64(v261, v215), v208);
											v264 = fla((cx.fp as u64).wrapping_add(33792), 16);
											ia5f1fbd76d8c8475(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v208, v212, v260, v161, v263);
											v266 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v208, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v208, 16);
											v269 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v270 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v271 = add64(v270, v215);
											v272 = lda_u64(v271, v208);
											{ let i = words1(iota(0)); stj_u64(v208, v272, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v274 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v275 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v276 = add64(v275, v215);
											v277 = lda_u64(v276, v208);
											{ let i = words1(iota(0)); stj_u64(v208, v277, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v279 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v280 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v281 = add64(v280, v215);
											v282 = lda_u64(v281, v208);
											{ let i = words1(iota(0)); stj_u64(v208, v282, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v284 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v285 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v286 = add64(v285, v215);
											v287 = lda_u64(v286, v208);
											{ let i = words1(iota(0)); stj_u64(v208, v287, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v289 = fla((cx.fp as u64).wrapping_add(35328), 16);
											i4703cd2a0ded8678(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v208, v269, v257);
											v291 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v208, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v208, 16);
											v294 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i153bdae4b9c9d3f8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v208, v279, v257);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v208, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v208, 16);
											v298 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 16);
											sta_u64(v271, v208, v298);
											v300 = ld_u64(((cx.fp as u64).wrapping_add(34312)) as *const u8, iota(0), 16);
											sta_u64(v276, v208, v300);
											v302 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 16);
											sta_u64(v281, v208, v302);
											v304 = ld_u64(((cx.fp as u64).wrapping_add(34824)) as *const u8, iota(0), 16);
											sta_u64(v286, v208, v304);
											v306 = bic_r(v208, v43);
											v307 = any(&v306);
											if v307 {
												v311 = bsl_r(v306, add_r(v193, splat(1u32 as u32)), v193);
												(v192, v193, v194, v195, v196) = (v306, v311, v224, v235, v252);
												continue 'l22;
											} else {
												(v199, v200, v201) = (v224, v235, v252);
												break 'b30;
											}
										} else {
											(v199, v200, v201) = (v194, v195, v196);
											break 'b30;
										}
									} else {
										(v199, v200, v201) = (v194, v195, v196);
										break 'b30;
									}
								}
								v202 = bic_r(v173, v43);
								v203 = bsl_r(v202, splat(if true { u32::MAX } else { 0 }), v163);
								v204 = any(&v202);
								if v204 {
									v315 = bsl_r(v202, add_r(v161, splat(1u32 as u32)), v161);
									(v160, v161, v162, v163, v164, v165, v166) = (v202, v315, v189, v203, v199, v200, v201);
									continue 'l14;
								} else {
									v169 = v189;
									break 'b21;
								}
							}
						} else {
							v169 = v162;
							break 'b21;
						}
					} else {
						v169 = v162;
						break 'b21;
					}
				}
				(v318, v319, v320, v321) = (v44, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
				'l23: loop {
					v322 = any(&v318);
					if v322 {
						v325 = clt_r(v319, v40);
						v326 = and_r(v318, v325);
						v327 = any(&v326);
						if v327 {
							v330 = fla((cx.fp as u64).wrapping_add(36864), 104);
							cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), l64(v37), &v326, 104);
							v332 = fla((cx.fp as u64).wrapping_add(36900), 104);
							v333 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
							v334 = fla((cx.fp as u64).wrapping_add(36952), 104);
							v335 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
							v342 = bsl_r(v326, add_r(v333, mul_r(add_r(mul_r(add_r(mul_r(v34, v335), v36), splat(6u32 as u32)), v319), splat(64u32 as u32))), v320);
							v343 = lda_u64(v37, v326);
							v345 = add64(v343, cat_w(v342, R([vdupq_n_u32(0); 1])));
							v346 = fla((cx.fp as u64).wrapping_add(18176), 48);
							v347 = cat_w(v319, R([vdupq_n_u32(0); 1]));
							v348 = mul64(v347, splat64(8u64 as u64));
							v350 = lda_u64(add64(v346, v348), v326);
							sta_u64(v345, v326, v350);
							v352 = lda_u64(v37, v326);
							v355 = add64(v352, cat_w(add_r(v342, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v356 = fla((cx.fp as u64).wrapping_add(19712), 48);
							v358 = lda_u64(add64(v356, v348), v326);
							sta_u64(v355, v326, v358);
							v360 = lda_u64(v37, v326);
							v363 = add64(v360, cat_w(add_r(v342, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v364 = fla((cx.fp as u64).wrapping_add(22784), 48);
							v366 = lda_u64(add64(v364, v348), v326);
							sta_u64(v363, v326, v366);
							v368 = lda_u64(v37, v326);
							v371 = add64(v368, cat_w(add_r(v342, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
							v372 = fla((cx.fp as u64).wrapping_add(25856), 48);
							v374 = lda_u64(add64(v372, v348), v326);
							sta_u64(v371, v326, v374);
							v376 = lda_u64(v37, v326);
							v379 = add64(v376, cat_w(add_r(v342, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
							v380 = fla((cx.fp as u64).wrapping_add(24320), 48);
							v382 = lda_u64(add64(v380, v348), v326);
							sta_u64(v379, v326, v382);
							v384 = lda_u64(v37, v326);
							v387 = add64(v384, cat_w(add_r(v342, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
							v388 = fla((cx.fp as u64).wrapping_add(27392), 48);
							v390 = lda_u64(add64(v388, v348), v326);
							sta_u64(v387, v326, v390);
							v392 = lda_u64(v37, v326);
							v395 = add64(v392, cat_w(add_r(v342, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
							v396 = fla((cx.fp as u64).wrapping_add(28928), 24);
							v399 = lda_u32(add64(v396, mul64(v347, splat64(4u64 as u64))), v326);
							v402 = and_r(ceq_r(v319, splat(0u32 as u32)), v169);
							v403 = and_r(v326, v402);
							v404 = bic_r(v326, v402);
							v406 = bsl_r(v404, splat(0u32 as u32), bsl_r(v403, splat(65536u32 as u32), v321));
							sta_u32(v395, v326, orr_r(v399, v406));
							v409 = bic_r(v326, v43);
							v410 = any(&v409);
							if v410 {
								v414 = bsl_r(v409, add_r(v319, splat(1u32 as u32)), v319);
								(v318, v319, v320, v321) = (v409, v414, v342, v406);
								continue 'l23;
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
	} else {
		return ;
	}
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3967f4c08d94c035(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i442ffba99f773814(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `order_rank_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i397390aa28f50eb7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v22: u32;
	let mut v19: u64;
	let mut v20: u32;
	'b3: {
		v0 = k;
		v6 = (cx.fp as u64).wrapping_add(7424);
		v7 = (cx.fp as u64).wrapping_add(12032);
		i964597a70e501e81(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 144);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = (cx.fp as u64).wrapping_add(7560);
		v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
		if v16 {
			v22 = 0u32;
			break 'b3;
		} else {
			v19 = (cx.fp as u64).wrapping_add(7532);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	return v22;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39fb6b7821803147(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: i64, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: i64;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v14 = i16346b93faed6c09(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a5, v13, a6);
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = (a2 as i64);
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				ic570e9da6c2e25a0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i0580022b2bc68e41(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = ib94bdc56e036db8b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a36eefa97d2c92e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v189: R<1>;
	let mut v194: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: u64;
	let mut v212: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v296: bool;
	let mut v259: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v323: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v273: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v332: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = ic7299882d5c7787c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = clt_r(v137, splat(v133 as u32));
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								v156 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v137));
								v157 = add_r(v156, splat(4u32 as u32));
								v160 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v157), 1);
								v161 = add_r(v156, splat(8u32 as u32));
								v164 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v161), 1);
								v166 = bsl_r(v151, add_r(v138, v160), v138);
								v169 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v156), 1);
								v172 = bsl_r(v151, add_r(v139, mul_r(v160, v169)), v139);
								v173 = cgt_r(v160, splat(0u32 as u32));
								v174 = and_r(v164, splat(65535u32 as u32));
								v177 = and_r(v173, cgt_r(v174, v140));
								v178 = and_r(v151, v177);
								v179 = bsl_r(v178, v174, v140);
								v183 = bsl_r(v151, add_r(v141, mul_r(v160, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v141);
								v184 = bic_r(v151, v125);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137, v138, v139, v140, v141) = (v184, v189, v166, v172, v179, v183);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v183, v166, v172, v179);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v192, v193) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b26: {
							v194 = any(&v192);
							if v194 {
								v217 = clt_r(v193, mul_r(splat(2u32 as u32), v144));
								v218 = and_r(v192, v217);
								v219 = any(&v218);
								if v219 {
									v223 = bsl_r(v218, mul_r(v193, splat(2u32 as u32)), v193);
									v224 = bic_r(v218, v125);
									(v192, v193) = (v224, v223);
									continue 'l21;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v198 = 1200u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v199 = (!7u32);
						v200 = (v198 & v199);
						v202 = add_r(splat(v200 as u32), mul_r(splat(8u32 as u32), v193));
						v203 = mul_r(splat(4u32 as u32), v145);
						v204 = add_r(v202, v203);
						v207 = and_r(add_r(add_r(v204, v203), splat(7u32 as u32)), splat(v199 as u32));
						v209 = add_r(v207, mul_r(splat(4u32 as u32), v146));
						v211 = (l64(cat_w(v209, R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
						v212 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, v211);
						if ((!v212)) {
							return ;
						} else {
							if v127 {
								(v231, v232, v233, v234) = (v126, splat(0u32 as u32), splat(0u32 as u32), v207);
								'l31: loop {
									'b36: {
										v235 = any(&v231);
										if v235 {
											v238 = clt_r(v232, splat(v133 as u32));
											v239 = and_r(v231, v238);
											v240 = any(&v239);
											if v240 {
												v244 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v232));
												v246 = add64(splat64(v132 as u64), cat_w(v244, R([vdupq_n_u32(0); 1])));
												v247 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v239, v244), 1);
												v248 = add_r(v244, splat(4u32 as u32));
												v251 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v239, v248), 1);
												{ let i = words1(v244); stj_u32(v239, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												(v255, v256, v257, v258) = (v239, splat(0u32 as u32), v233, v234);
												'l37: loop {
													'b47: {
														v259 = any(&v255);
														if v259 {
															v267 = clt_r(v256, v251);
															v268 = and_r(v255, v267);
															v269 = any(&v268);
															if v269 {
																v273 = add_r(v202, mul_r(splat(4u32 as u32), v257));
																{ let i = words1(v273); stj_u32(v268, v258, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v278 = bsl_r(v268, add_r(v257, splat(1u32 as u32)), v257);
																v281 = bsl_r(v268, add_r(v258, mul_r(splat(4u32 as u32), v247)), v258);
																v282 = bic_r(v268, v125);
																v283 = any(&v282);
																if v283 {
																	v287 = bsl_r(v282, add_r(v256, splat(1u32 as u32)), v256);
																	(v255, v256, v257, v258) = (v282, v287, v278, v281);
																	continue 'l37;
																} else {
																	(v261, v262) = (v278, v281);
																	break 'b47;
																}
															} else {
																(v261, v262) = (v257, v258);
																break 'b47;
															}
														} else {
															(v261, v262) = (v257, v258);
															break 'b47;
														}
													}
													v263 = bic_r(v239, v125);
													v264 = any(&v263);
													if v264 {
														v291 = bsl_r(v263, add_r(v232, splat(1u32 as u32)), v232);
														(v231, v232, v233, v234) = (v263, v291, v261, v262);
														continue 'l31;
													} else {
														(v294, v295) = (v126, splat(0u32 as u32));
														break 'b36;
													}
												}
											} else {
												(v294, v295) = (v126, splat(0u32 as u32));
												break 'b36;
											}
										} else {
											(v294, v295) = (v126, splat(0u32 as u32));
											break 'b36;
										}
									}
									'l36: loop {
										'b44: {
											v296 = any(&v294);
											if v296 {
												v317 = clt_r(v295, mul_r(splat(2u32 as u32), v193));
												v318 = and_r(v294, v317);
												v319 = any(&v318);
												if v319 {
													v323 = add_r(splat(v200 as u32), mul_r(splat(4u32 as u32), v295));
													{ let i = words1(v323); stj_u32(v318, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v327 = bic_r(v318, v125);
													v328 = any(&v327);
													if v328 {
														v332 = bsl_r(v327, add_r(v295, splat(1u32 as u32)), v295);
														(v294, v295) = (v327, v332);
														continue 'l36;
													} else {
														break 'b44;
													}
												} else {
													break 'b44;
												}
											} else {
												break 'b44;
											}
										}
										(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
										(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v126)] as u32));
										(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v126)] as u32));
										(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v126)] as u32));
										(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v200);
										(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v202)[last(&v126)] as u32));
										(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v126)] as u32));
										(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v126)] as u32));
										return ;
									}
								}
							} else {
								return ;
							}
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a64b358151b10ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a83daf59f78bb2e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	v0 = k;
	v17 = fla((cx.fp as u64).wrapping_add(3840), 32);
	v19 = ceq_r(a2, splat(0u32 as u32));
	v20 = bic_r(v0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v20, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64).wrapping_add(3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(3844), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(3848), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(3852), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3856), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(3860), 32);
	v32 = lda_u64(a0, v0);
	v34 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v35 = add_r(v34, a1);
	v37 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v39 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v49 = lda_u32(add64(v32, cat_w(add_r(add_r(v37, mul_r(add_r(mul_r(add_r(mul_r(v35, v39), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v49, a2), |j| (((cx.fp as u64).wrapping_add(3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(3864), 32);
	v54 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v56 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v58 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v54, mul_r(add_r(mul_r(v56, v58), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(3868), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(3840), &v0, 32);
	return ;
}

