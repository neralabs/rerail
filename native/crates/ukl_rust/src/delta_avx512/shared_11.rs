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
pub(super) unsafe fn i2a892c211775f3de(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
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

/// `rr_leaf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ad928efb6d79c0b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = i7d41e6286af75e2b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v13);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v13);
			v20 = i7e51b2b9c132e280(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b3f68bcb8755b3d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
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
		v14 = i35a23f7539b9afaa(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a5, v13, a6);
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u64(add64(a0, splat64(168u64 as u64)), v18);
				v23 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				i2ed3af1e7b7f55c2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i2ed4b24022854553(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i9bc65ff11f1f262a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b3ff07e46406a37(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i298d955b051e65a1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b41172c5d82f72b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b3: {
		v1 = k;
		v11 = ib07738348e876537(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v12 = cne_r(v11, splat(4294967295u32 as u32));
		v13 = v12;
		v14 = and_r(v1, v13);
		v16 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
		v18 = and_r(v12, cne_r(v16, splat(0u32 as u32)));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lda_u32(add64(a1, splat64(28u64 as u64)), v20);
			v26 = add_r(mul_r(v24, splat(8u32 as u32)), v11);
			v28 = lda_u32(add64(a0, splat64(324u64 as u64)), v20);
			v34 = lda_u32(add64(a0, cat_w(add_r(add_r(v28, mul_r(splat(128u32 as u32), v26)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
			v36 = bsl_r(v20, cne_r(v34, splat(0u32 as u32)), v18);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	v40 = v39;
	v41 = bic_r(v1, v40);
	return bsl_r(v41, splat(4294967295u32 as u32), v11);
}

/// `rel_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b8b5ca8e39c3831(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 15] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b9802f8df011e42(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: i64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, a1, a2);
				v22 = fla((cx.fp as u64).wrapping_add(14080), 80);
				idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, v21);
				v24 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v16, a3, a4, v17);
				v30 = ne64(v27, splat64(v28 as u64));
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `own_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b9bde1ca668e064(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v9 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v10 = v9;
		v11 = and_r(v1, v10);
		v12 = bic_r(v1, v10);
		v14 = lda_u64(add64(a0, splat64(8u64 as u64)), v11);
		v16 = lda_u32(add64(v14, splat64(4u64 as u64)), v11);
		v17 = any(&v12);
		if v17 {
			v19 = lda_u64(a0, v12);
			v21 = lda_u32(add64(a0, splat64(16u64 as u64)), v12);
			v26 = lda_u32(add64(v19, cat_w(add_r(add_r(v21, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v12);
			v27 = bsl_r(v12, v26, v16);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v16;
			break 'b3;
		}
	}
	return v30;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2baece470f2a1bc7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i584051c64dc6a1c0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i66518b97d93df6e0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c4f5c06bf007a7e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i086bffa662bc231e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i91d4443f42724310(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v128, v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i7bdb8cecaed25c2f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v124, v125);
			v141 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v94, 352);
			i418d020ce5291dea(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_retract_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d120e4b4a15ce02(cx: Cx) {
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
	ia48218a8f15e4b63(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d129028b4e3d9df(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<2>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	'b3: {
		v3 = k;
		v18 = lo::<1, 2>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 1])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dae0f83930f73ce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v2); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i188aea2998c11a4b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2db2688285d9dcef(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	v1 = k;
	v8 = i39ef7115ff9a428c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = if1b54a2276343759(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dce543c6b7ce72e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v80: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v99: u32;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2) & 15] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2) & 15] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, 0u32, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(splat(v41 as u32), v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, splat(4u32.wrapping_mul(v41) as u32)), R([vdupq_n_u32(0); 1])));
							if ((v41 == 3u32)) {
								v80 = bsl_r(v69, splat(0u32 as u32), v42);
								(v94, v95, v96) = (v80, v43, v44);
								break 'b13;
							} else {
								v82 = lda_u32(v29, v69);
								v83 = bsl_r(v69, v82, v43);
								v88 = bsl_r(v69, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v83, a1), splat(v41 as u32)))), v44);
								v91 = lda_u32(add64(a0, cat_w(v88, R([vdupq_n_u32(0); 1]))), v69);
								v92 = bsl_r(v69, v91, v42);
								(v94, v95, v96) = (v92, v83, v88);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v94);
						if v70 {
							v99 = v41.wrapping_add(1u32);
							(v40, v41, v42, v43, v44) = (v69, v99, v94, v95, v96);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 1]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i1e7d79eab7a3b002(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e1a8f37d4a523b0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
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
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v19);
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

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e54339750572cfa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v132: R<1>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v150: R<1>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words1(v114)[first(&v65) & 15] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = i9400c1f079cb2581(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = i367b919793e6033c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words1(v152)[first(&v65) & 15] as u32);
											i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ec4c51785b04c5c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ed3af1e7b7f55c2(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v112: R<1>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(32u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 32);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v57 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 32);
				v58 = add64(a0, splat64(64u64 as u64));
				v60 = add64(v58, splat64(v29.wrapping_mul(8u64) as u64));
				v61 = lda_u64(v60, v36);
				v62 = lda_u32(v31, v36);
				iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v61, v62, splat(0u32 as u32), a2);
				v64 = lda_u64(v60, v36);
				v65 = lda_u32(v31, v36);
				iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v64, v65, splat(1u32 as u32), a3);
				v68 = cgt_r(v57, splat(2u32 as u32));
				v69 = and_r(v36, v68);
				v70 = any(&v69);
				if v70 {
					v78 = lda_u64(v60, v69);
					v79 = lda_u32(v31, v69);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v69, v78, v79, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v84 = cgt_r(v57, splat(3u32 as u32));
				v85 = and_r(v36, v84);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v60, v85);
					v89 = lda_u32(v31, v85);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v88, v89, splat(3u32 as u32), splat64(a5 as u64));
					v91 = lda_u64(v60, v85);
					v92 = lda_u32(v31, v85);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v91, v92, splat(4u32 as u32), a6);
					v94 = lda_u64(v60, v85);
					v95 = lda_u32(v31, v85);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v94, v95, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v99 = lda_u64(v60, v36);
			v100 = lda_u32(v31, v36);
			v102 = lda_u32(add64(a0, splat64(132u64 as u64)), v36);
			v104 = lda_u64(add64(v99, splat64(600u64 as u64)), v36);
			sta_u32(add64(v99, add64(v104, cat_w(mul_r(splat(4u32 as u32), v100), R([vdupq_n_u32(0); 1])))), v36, v102);
			if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v99, v100, v102);
			v112 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v112, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v73 = add64(a0, splat64(v30 as u64));
	v74 = lda_u32(v73, v1);
	sta_u32(v73, v1, add_r(v74, splat(1u32 as u32)));
	return ;
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ed4b24022854553(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v26: R<1>;
	let mut v49: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v0);
	v13 = add64(a0, splat64(32u64 as u64));
	v14 = lda_u64(v11, v0);
	v15 = i7e51b2b9c132e280(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20, v21) = (v0, v15, splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v30 = cne_r(v18, splat(4294967295u32 as u32));
				v31 = and_r(v17, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i7d41e6286af75e2b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v18);
					v39 = bsl_r(v31, R(core::array::from_fn(|r| vshlq_u32(and_r(v35, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v19);
					v41 = ceq_r(v39, splat(a2 as u32));
					v42 = and_r(v31, v41);
					v43 = bsl_r(v42, v18, v20);
					v44 = orr_r(v21, v42);
					v45 = bic_r(v31, v44);
					v46 = any(&v45);
					if v46 {
						v49 = i461ec06ba2ca7b1d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v45, a0, a1, v18);
						(v17, v18, v19, v20, v21) = (v45, v49, v39, v43, v44);
						continue 'l1;
					} else {
						(v24, v25) = (v44, v43);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

