//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibc967d2b50a982d3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v15: u32;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v57: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: u64;
	let mut v175: i64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v275: i64;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v286: bool;
	let mut v662: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v313: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v373: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v346: i64;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v406: R<4>;
	let mut v408: i64;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v596: i64;
	let mut v597: R<4>;
	let mut v598: i64;
	let mut v600: i64;
	let mut v601: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v605: R<2>;
	let mut v606: u32;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v459: bool;
	let mut v615: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v472: i64;
	let mut v473: R<4>;
	let mut v474: i64;
	let mut v476: i64;
	let mut v477: R<4>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v579: i64;
	let mut v580: R<4>;
	let mut v581: i64;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v518: i64;
	let mut v519: R<4>;
	let mut v520: i64;
	let mut v522: i64;
	let mut v523: R<4>;
	let mut v632: i64;
	let mut v633: i64;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v527: R<2>;
	let mut v528: u32;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v649: u32;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v554: i64;
	let mut v555: i64;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v571: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v53 = i124144445112ead3(cx, fp.wrapping_add(6144), v1, a0, a2);
		if v53 {
			v55 = i82cd79c9c32b9e79(cx, fp.wrapping_add(6144), v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i19442801eb76b750(cx, fp.wrapping_add(7168), v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v15);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = i4a8dcbc9d5209b1e(cx, fp.wrapping_add(7168), v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = i1411c2fb98172413(cx, fp.wrapping_add(7168), v94, a0, v79);
								v103 = ceq_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i0a309db0749d9e85(cx, fp.wrapping_add(6144), v112, a0, a2, v79);
									(v78, v79, v80, v81) = (v112, v116, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v120 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v121 = orr_r(v67, v89);
							(v124, v125) = (v121, v120);
							break 'b19;
						} else {
							(v124, v125) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v126 = bic_r(v86, v124);
					v127 = any(&v126);
					if v127 {
						'b24: {
							v129 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v126, a0, v85, 29u32);
							v131 = cne_r(v129, splat(4294967295u32 as u32));
							v132 = and_r(v126, v131);
							v133 = any(&v132);
							if v133 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(v85)[last(&v132)] as u32));
								v137 = bsl_r(v132, splat(6u32 as u32), v125);
								v138 = orr_r(v124, v132);
								(v141, v142) = (v138, v137);
								break 'b24;
							} else {
								(v141, v142) = (v124, v125);
								break 'b24;
							}
						}
						v143 = bic_r(v126, v141);
						v144 = any(&v143);
						if v144 {
							'b29: {
								v146 = ib40830da811d01a4(cx, fp.wrapping_add(6144), v143, a0, a2, 28u32);
								v148 = cne_r(v146, splat(4294967295u32 as u32));
								v149 = and_r(v143, v148);
								v150 = any(&v149);
								if v150 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v154 = bsl_r(v149, splat(7u32 as u32), v142);
									v155 = orr_r(v141, v149);
									(v158, v159) = (v155, v154);
									break 'b29;
								} else {
									(v158, v159) = (v141, v142);
									break 'b29;
								}
							}
							v160 = bic_r(v143, v158);
							v161 = any(&v160);
							if v161 {
								v163 = (fp as u64).wrapping_add(1792);
								v164 = i426e0d8974f41f37(cx, fp.wrapping_add(6144), v160, a0, v85, v163, a3);
								v166 = cne_r(v164, splat(4294967295u32 as u32));
								v167 = and_r(v160, v166);
								v168 = bsl_r(v167, v164, v159);
								v169 = orr_r(v158, v167);
								v170 = bic_r(v160, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v174 = a0.wrapping_add(176u64);
										v175 = (((v174 as u64)) as *const i64).read_unaligned();
										v176 = (a2 as i64);
										v177 = (((v163 as u64)) as *const i64).read_unaligned();
										i54543c482fcda97e(cx, fp.wrapping_add(6144), v170, a1, 0u32, splat64(v175 as u64), splat64(v176 as u64), splat64(v177 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v179 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v170, a0, v85, 30u32);
										v181 = cne_r(v179, splat(4294967295u32 as u32));
										v182 = and_r(v170, v181);
										v183 = any(&v182);
										if v183 {
											v186 = i05fd865fcf8fb263(cx, fp.wrapping_add(6144), v182, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v179, a3);
											v188 = cne_r(v186, splat(4294967295u32 as u32));
											v189 = and_r(v182, v188);
											v190 = bsl_r(v189, v186, v168);
											v191 = orr_r(v169, v189);
											(v194, v195) = (v191, v190);
											break 'b36;
										} else {
											(v194, v195) = (v169, v168);
											break 'b36;
										}
									}
									v196 = bic_r(v170, v194);
									v197 = any(&v196);
									if v197 {
										v199 = ib40830da811d01a4(cx, fp.wrapping_add(6144), v196, a0, a2, 27u32);
										v201 = ceq_r(v199, splat(4294967295u32 as u32));
										v202 = and_r(v196, v201);
										v203 = bsl_r(v202, splat(4294967295u32 as u32), v195);
										v204 = orr_r(v194, v202);
										v205 = bic_r(v196, v204);
										v206 = any(&v205);
										if v206 {
											'b43: {
												v209 = i1411c2fb98172413(cx, fp.wrapping_add(7168), v205, a0, v199);
												v212 = cne_r(and_r(v209, splat(65535u32 as u32)), splat(23u32 as u32));
												v213 = and_r(v205, v212);
												v214 = any(&v213);
												if v214 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(v199)[last(&v213)] as u32));
													v218 = bsl_r(v213, splat(8u32 as u32), v203);
													v219 = orr_r(v204, v213);
													(v222, v223) = (v219, v218);
													break 'b43;
												} else {
													(v222, v223) = (v204, v203);
													break 'b43;
												}
											}
											v224 = bic_r(v205, v222);
											v225 = any(&v224);
											if v225 {
												v227 = (((v71 as u64)) as *const u64).read_unaligned();
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = i4a8dcbc9d5209b1e(cx, fp.wrapping_add(7168), v224, v227, v73, v228, v199);
												(v232, v233, v234, v235, v236) = (v224, v229, v222, splat((0i64 as i32) as u32), v223);
												'l46: loop {
													'b51: {
														v237 = any(&v232);
														if v237 {
															v245 = cne_r(v233, splat(4294967295u32 as u32));
															v246 = and_r(v232, v245);
															v247 = any(&v246);
															if v247 {
																'b56: {
																	v250 = i360dea535940eded(cx, fp.wrapping_add(6144), v246, a0, v233);
																	v252 = ceq_r(v250, R([vdupq_n_u32(0); 2]));
																	v253 = and_r(v246, v252);
																	v254 = bic_r(v246, v253);
																	v255 = bic_r(v254, v234);
																	v256 = any(&v255);
																	if v256 {
																		'b57: {
																			v259 = i1411c2fb98172413(cx, fp.wrapping_add(7168), v255, a0, v233);
																			v260 = and_r(v259, splat(65535u32 as u32));
																			v262 = ceq_r(v260, splat(25u32 as u32));
																			v263 = and_r(v255, v262);
																			v264 = bic_r(v255, v262);
																			v265 = any(&v263);
																			if v265 {
																				v275 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v276 = idb43174d68413e64(cx, fp.wrapping_add(6144), v263, a0, a1, a2, v235, v275, v233, a3);
																				v278 = cne_r(v276, splat(4294967295u32 as u32));
																				v279 = and_r(v263, v278);
																				v280 = bsl_r(v279, v276, v236);
																				v281 = orr_r(v234, v279);
																				(v284, v285) = (v280, v281);
																				break 'b57;
																			} else {
																				(v284, v285) = (v236, v234);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v286 = any(&v264);
																			if v286 {
																				'b67: {
																					v289 = ceq_r(v260, splat(26u32 as u32));
																					v290 = and_r(v264, v289);
																					v291 = bic_r(v264, v289);
																					v292 = any(&v290);
																					if v292 {
																						'b68: {
																							v304 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v290, a0, v233, 33u32);
																							v306 = ceq_r(v304, splat(4294967295u32 as u32));
																							v307 = and_r(v290, v306);
																							v308 = any(&v307);
																							if v308 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v307)] as u32));
																								v316 = bsl_r(v307, splat(9u32 as u32), v284);
																								v317 = orr_r(v285, v307);
																								(v320, v321) = (v317, v316);
																								break 'b68;
																							} else {
																								(v320, v321) = (v285, v284);
																								break 'b68;
																							}
																						}
																						v322 = bic_r(v290, v253);
																						v323 = bic_r(v322, v320);
																						v324 = any(&v323);
																						if v324 {
																							'b80: {
																								v326 = i1411c2fb98172413(cx, fp.wrapping_add(7168), v323, a0, v304);
																								v329 = cne_r(and_r(v326, splat(65535u32 as u32)), splat(25u32 as u32));
																								v330 = and_r(v323, v329);
																								v331 = any(&v330);
																								if v331 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v304)[last(&v330)] as u32));
																									v335 = bsl_r(v330, splat(10u32 as u32), v321);
																									v336 = orr_r(v320, v330);
																									(v339, v340) = (v336, v335);
																									break 'b80;
																								} else {
																									(v339, v340) = (v320, v321);
																									break 'b80;
																								}
																							}
																							v341 = bic_r(v323, v253);
																							v342 = bic_r(v341, v339);
																							v343 = any(&v342);
																							if v343 {
																								v346 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v347 = idb43174d68413e64(cx, fp.wrapping_add(6144), v342, a0, a1, a2, v235, v346, v304, a3);
																								v349 = cne_r(v347, splat(4294967295u32 as u32));
																								v350 = and_r(v342, v349);
																								v351 = bsl_r(v350, v347, v340);
																								v352 = orr_r(v339, v350);
																								(v311, v312) = (v351, v352);
																								break 'b67;
																							} else {
																								(v311, v312) = (v340, v339);
																								break 'b67;
																							}
																						} else {
																							(v311, v312) = (v321, v320);
																							break 'b67;
																						}
																					} else {
																						(v311, v312) = (v284, v285);
																						break 'b67;
																					}
																				}
																				v313 = any(&v291);
																				if v313 {
																					'b79: {
																						v356 = ceq_r(v260, splat(27u32 as u32));
																						v357 = and_r(v291, v356);
																						v358 = bic_r(v291, v356);
																						v359 = any(&v357);
																						if v359 {
																							'b81: {
																								v362 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v357, a0, v233, 35u32);
																								v364 = ceq_r(v362, splat(4294967295u32 as u32));
																								v365 = and_r(v357, v364);
																								v366 = any(&v365);
																								if v366 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v365)] as u32));
																									v376 = bsl_r(v365, splat(11u32 as u32), v311);
																									v377 = orr_r(v312, v365);
																									(v380, v381) = (v377, v376);
																									break 'b81;
																								} else {
																									(v380, v381) = (v312, v311);
																									break 'b81;
																								}
																							}
																							v382 = bic_r(v357, v253);
																							v383 = bic_r(v382, v380);
																							v384 = any(&v383);
																							if v384 {
																								'b90: {
																									v386 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v383, a0, v233, 36u32);
																									v388 = ceq_r(v386, splat(4294967295u32 as u32));
																									v389 = bic_r(v383, v388);
																									v390 = any(&v389);
																									if v390 {
																										v393 = i1411c2fb98172413(cx, fp.wrapping_add(7168), v389, a0, v386);
																										v395 = bsl_r(v389, and_r(v393, splat(65535u32 as u32)), splat(0u32 as u32));
																										v398 = v395;
																										break 'b90;
																									} else {
																										v398 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v399 = ceq_r(v398, splat(31u32 as u32));
																									v401 = orr_r(v399, ceq_r(v398, splat(32u32 as u32)));
																									v402 = v401;
																									v403 = and_r(v383, v402);
																									v404 = any(&v403);
																									if v404 {
																										v406 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(6144), v403, a0, v362);
																										v408 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v410 = bsl_r(v403, eq64(v406, splat64(v408 as u64)), v401);
																										v413 = v410;
																										break 'b93;
																									} else {
																										v413 = v401;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v414 = v413;
																									v415 = and_r(v383, v414);
																									v416 = any(&v415);
																									if v416 {
																										'b99: {
																											v418 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v415, a0, v233, 34u32);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v415, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v421)] as u32));
																												v434 = bsl_r(v421, splat(12u32 as u32), v381);
																												v435 = orr_r(v380, v421);
																												(v438, v439) = (v435, v434);
																												break 'b99;
																											} else {
																												(v438, v439) = (v380, v381);
																												break 'b99;
																											}
																										}
																										v440 = bic_r(v415, v253);
																										v441 = bic_r(v440, v438);
																										v442 = any(&v441);
																										if v442 {
																											'b111: {
																												v444 = v399;
																												v445 = and_r(v441, v444);
																												v446 = bic_r(v441, v444);
																												v447 = any(&v445);
																												if v447 {
																													'b114: {
																														v450 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v445, a0, v386, 39u32);
																														v452 = ceq_r(v450, splat(4294967295u32 as u32));
																														v453 = and_r(v445, v452);
																														v454 = any(&v453);
																														if v454 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v453)] as u32));
																															v462 = bsl_r(v453, splat(16u32 as u32), v439);
																															v463 = orr_r(v438, v453);
																															(v466, v467) = (v463, v462);
																															break 'b114;
																														} else {
																															(v466, v467) = (v438, v439);
																															break 'b114;
																														}
																													}
																													v468 = bic_r(v445, v253);
																													v469 = bic_r(v468, v466);
																													v470 = any(&v469);
																													if v470 {
																														v472 = (((v174 as u64)) as *const i64).read_unaligned();
																														v473 = sx64(v235);
																														v474 = ((-1i64 as i32) as i64);
																														v476 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v477 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(6144), v469, a0, v450);
																														i54543c482fcda97e(cx, fp.wrapping_add(6144), v469, a1, 1u32, splat64(v472 as u64), splat64(v176 as u64), v473, splat64(v474 as u64), splat64(v476 as u64), v477);
																														v479 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v469, a0, v386, 30u32);
																														v481 = cne_r(v479, splat(4294967295u32 as u32));
																														v482 = and_r(v469, v481);
																														v483 = any(&v482);
																														if v483 {
																															v486 = i05fd865fcf8fb263(cx, fp.wrapping_add(6144), v482, a0, a1, splat(a2 as u32), v235, v479, a3);
																															v488 = cne_r(v486, splat(4294967295u32 as u32));
																															v489 = and_r(v482, v488);
																															v490 = bsl_r(v489, v486, v467);
																															v491 = orr_r(v466, v489);
																															(v457, v458) = (v490, v491);
																															break 'b111;
																														} else {
																															(v457, v458) = (v467, v466);
																															break 'b111;
																														}
																													} else {
																														(v457, v458) = (v467, v466);
																														break 'b111;
																													}
																												} else {
																													(v457, v458) = (v439, v438);
																													break 'b111;
																												}
																											}
																											'b122: {
																												v459 = any(&v446);
																												if v459 {
																													'b127: {
																														v494 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v446, a0, v386, 35u32);
																														v496 = ceq_r(v494, splat(4294967295u32 as u32));
																														v497 = and_r(v446, v496);
																														v498 = any(&v497);
																														if v498 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v497)] as u32));
																															v508 = bsl_r(v497, splat(17u32 as u32), v457);
																															v509 = orr_r(v458, v497);
																															(v512, v513) = (v509, v508);
																															break 'b127;
																														} else {
																															(v512, v513) = (v458, v457);
																															break 'b127;
																														}
																													}
																													v514 = bic_r(v446, v253);
																													v515 = bic_r(v514, v512);
																													v516 = any(&v515);
																													if v516 {
																														v518 = (((v174 as u64)) as *const i64).read_unaligned();
																														v519 = sx64(v235);
																														v520 = ((-1i64 as i32) as i64);
																														v522 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v523 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(6144), v515, a0, v494);
																														i54543c482fcda97e(cx, fp.wrapping_add(6144), v515, a1, 1u32, splat64(v518 as u64), splat64(v176 as u64), v519, splat64(v520 as u64), splat64(v522 as u64), v523);
																														if v516 {
																															(v527, v528, v529, v530) = (v515, 0u32, v513, v512);
																															'l138: loop {
																																'b145: {
																																	if ((v528 == 0u32)) {
																																		v537 = 34u32;
																																		break 'b145;
																																	} else {
																																		v537 = 36u32;
																																		break 'b145;
																																	}
																																}
																																'b150: {
																																	v538 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v527, a0, v386, v537);
																																	v540 = ceq_r(v538, splat(4294967295u32 as u32));
																																	v541 = and_r(v527, v540);
																																	v542 = any(&v541);
																																	if v542 {
																																		(((a3 as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v541)] as u32));
																																		v545 = bsl_r(v541, splat(18u32 as u32), v529);
																																		v546 = orr_r(v530, v541);
																																		(v549, v550) = (v546, v545);
																																		break 'b150;
																																	} else {
																																		(v549, v550) = (v530, v529);
																																		break 'b150;
																																	}
																																}
																																'b153: {
																																	v551 = bic_r(v527, v549);
																																	v552 = any(&v551);
																																	if v552 {
																																		v554 = (((v174 as u64)) as *const i64).read_unaligned();
																																		v555 = (v528 as i64);
																																		i54543c482fcda97e(cx, fp.wrapping_add(6144), v551, a1, 2u32, splat64(v554 as u64), splat64(v176 as u64), v519, splat64(v520 as u64), splat64(v555 as u64), cat_w(v538, R([vdupq_n_u32(0); 2])));
																																		v558 = ieb5441ab15daae1a(cx, fp.wrapping_add(6144), v551, a0, a1, v538, a3);
																																		v560 = cne_r(v558, splat(4294967295u32 as u32));
																																		v561 = and_r(v551, v560);
																																		v562 = bsl_r(v561, v558, v550);
																																		v563 = orr_r(v549, v561);
																																		(v566, v567) = (v563, v562);
																																		break 'b153;
																																	} else {
																																		(v566, v567) = (v549, v550);
																																		break 'b153;
																																	}
																																}
																																v568 = bic_r(v527, v566);
																																v569 = any(&v568);
																																if v569 {
																																	v571 = v528.wrapping_add(1u32);
																																	if v569 {
																																		if ((v571 < 2u32)) {
																																			(v527, v528, v529, v530) = (v568, v571, v567, v566);
																																			continue 'l138;
																																		} else {
																																			(v501, v502) = (v566, v567);
																																			break 'b122;
																																		}
																																	} else {
																																		(v501, v502) = (v566, v567);
																																		break 'b122;
																																	}
																																} else {
																																	(v501, v502) = (v566, v567);
																																	break 'b122;
																																}
																															}
																														} else {
																															(v501, v502) = (v512, v513);
																															break 'b122;
																														}
																													} else {
																														(v501, v502) = (v512, v513);
																														break 'b122;
																													}
																												} else {
																													(v501, v502) = (v458, v457);
																													break 'b122;
																												}
																											}
																											v503 = bic_r(v441, v253);
																											v504 = bic_r(v503, v501);
																											v505 = any(&v504);
																											if v505 {
																												v579 = (((v174 as u64)) as *const i64).read_unaligned();
																												v580 = sx64(v235);
																												v581 = ((-1i64 as i32) as i64);
																												i54543c482fcda97e(cx, fp.wrapping_add(6144), v504, a1, 2u32, splat64(v579 as u64), splat64(v176 as u64), v580, splat64(v581 as u64), splat64(v581 as u64), cat_w(v418, R([vdupq_n_u32(0); 2])));
																												v584 = ieb5441ab15daae1a(cx, fp.wrapping_add(6144), v504, a0, a1, v418, a3);
																												v586 = cne_r(v584, splat(4294967295u32 as u32));
																												v587 = and_r(v504, v586);
																												v588 = bsl_r(v587, v584, v502);
																												v589 = orr_r(v501, v587);
																												v590 = bic_r(v504, v589);
																												v592 = bsl_r(v590, add_r(v235, splat((1i64 as i32) as u32)), v235);
																												v593 = orr_r(v253, v590);
																												(v425, v426, v427, v428) = (v593, v589, v592, v588);
																												break 'b98;
																											} else {
																												(v425, v426, v427, v428) = (v253, v501, v235, v502);
																												break 'b98;
																											}
																										} else {
																											(v425, v426, v427, v428) = (v253, v438, v235, v439);
																											break 'b98;
																										}
																									} else {
																										(v425, v426, v427, v428) = (v253, v380, v235, v381);
																										break 'b98;
																									}
																								}
																								v429 = bic_r(v383, v425);
																								v430 = bic_r(v429, v426);
																								v431 = any(&v430);
																								if v431 {
																									v596 = (((v174 as u64)) as *const i64).read_unaligned();
																									v597 = sx64(v427);
																									v598 = ((-1i64 as i32) as i64);
																									v600 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v601 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(6144), v430, a0, v362);
																									i54543c482fcda97e(cx, fp.wrapping_add(6144), v430, a1, 1u32, splat64(v596 as u64), splat64(v176 as u64), v597, splat64(v598 as u64), splat64(v600 as u64), v601);
																									if v431 {
																										(v605, v606, v607, v608) = (v430, 0u32, v428, v426);
																										'l108: loop {
																											'b117: {
																												if ((v606 == 0u32)) {
																													v615 = 34u32;
																													break 'b117;
																												} else {
																													v615 = 36u32;
																													break 'b117;
																												}
																											}
																											'b130: {
																												v616 = i20c4dc979a37a782(cx, fp.wrapping_add(6144), v605, a0, v233, v615);
																												v618 = ceq_r(v616, splat(4294967295u32 as u32));
																												v619 = and_r(v605, v618);
																												v620 = any(&v619);
																												if v620 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v619)] as u32));
																													v623 = bsl_r(v619, splat(12u32 as u32), v607);
																													v624 = orr_r(v608, v619);
																													(v627, v628) = (v624, v623);
																													break 'b130;
																												} else {
																													(v627, v628) = (v608, v607);
																													break 'b130;
																												}
																											}
																											'b137: {
																												v629 = bic_r(v605, v627);
																												v630 = any(&v629);
																												if v630 {
																													v632 = (((v174 as u64)) as *const i64).read_unaligned();
																													v633 = (v606 as i64);
																													i54543c482fcda97e(cx, fp.wrapping_add(6144), v629, a1, 2u32, splat64(v632 as u64), splat64(v176 as u64), v597, splat64(v598 as u64), splat64(v633 as u64), cat_w(v616, R([vdupq_n_u32(0); 2])));
																													v636 = ieb5441ab15daae1a(cx, fp.wrapping_add(6144), v629, a0, a1, v616, a3);
																													v638 = cne_r(v636, splat(4294967295u32 as u32));
																													v639 = and_r(v629, v638);
																													v640 = bsl_r(v639, v636, v628);
																													v641 = orr_r(v627, v639);
																													(v644, v645) = (v641, v640);
																													break 'b137;
																												} else {
																													(v644, v645) = (v627, v628);
																													break 'b137;
																												}
																											}
																											v646 = bic_r(v605, v644);
																											v647 = any(&v646);
																											if v647 {
																												v649 = v606.wrapping_add(1u32);
																												if v647 {
																													if ((v649 < 2u32)) {
																														(v605, v606, v607, v608) = (v646, v649, v645, v644);
																														continue 'l108;
																													} else {
																														(v369, v370, v371, v372) = (v425, v645, v644, v427);
																														break 'b79;
																													}
																												} else {
																													(v369, v370, v371, v372) = (v425, v645, v644, v427);
																													break 'b79;
																												}
																											} else {
																												(v369, v370, v371, v372) = (v425, v645, v644, v427);
																												break 'b79;
																											}
																										}
																									} else {
																										(v369, v370, v371, v372) = (v425, v428, v426, v427);
																										break 'b79;
																									}
																								} else {
																									(v369, v370, v371, v372) = (v425, v428, v426, v427);
																									break 'b79;
																								}
																							} else {
																								(v369, v370, v371, v372) = (v253, v381, v380, v235);
																								break 'b79;
																							}
																						} else {
																							(v369, v370, v371, v372) = (v253, v311, v312, v235);
																							break 'b79;
																						}
																					}
																					v373 = any(&v358);
																					if v373 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v358)] as u32));
																						v658 = bsl_r(v358, splat(13u32 as u32), v370);
																						v659 = orr_r(v371, v358);
																						(v295, v296, v297, v298) = (v369, v659, v372, v658);
																						break 'b64;
																					} else {
																						(v295, v296, v297, v298) = (v369, v371, v372, v370);
																						break 'b64;
																					}
																				} else {
																					(v295, v296, v297, v298) = (v253, v312, v235, v311);
																					break 'b64;
																				}
																			} else {
																				(v295, v296, v297, v298) = (v253, v285, v235, v284);
																				break 'b64;
																			}
																		}
																		v299 = bic_r(v255, v295);
																		v300 = bic_r(v299, v296);
																		v302 = bsl_r(v300, add_r(v297, splat((1i64 as i32) as u32)), v297);
																		(v268, v269, v270) = (v296, v302, v298);
																		break 'b56;
																	} else {
																		(v268, v269, v270) = (v234, v235, v236);
																		break 'b56;
																	}
																}
																v271 = bic_r(v246, v268);
																v272 = any(&v271);
																if v272 {
																	v662 = iaf1122042897b9d0(cx, fp.wrapping_add(6144), v271, a0, v199, v233);
																	(v232, v233, v234, v235, v236) = (v271, v662, v268, v269, v270);
																	continue 'l46;
																} else {
																	(v239, v240) = (v268, v270);
																	break 'b51;
																}
															} else {
																(v239, v240) = (v234, v236);
																break 'b51;
															}
														} else {
															(v239, v240) = (v234, v236);
															break 'b51;
														}
													}
													v241 = bic_r(v224, v239);
													v242 = bsl_r(v241, splat(4294967295u32 as u32), v240);
													v61 = v242;
													break 'b3;
												}
											} else {
												v61 = v223;
												break 'b3;
											}
										} else {
											v61 = v203;
											break 'b3;
										}
									} else {
										v61 = v195;
										break 'b3;
									}
								} else {
									v61 = v168;
									break 'b3;
								}
							} else {
								v61 = v159;
								break 'b3;
							}
						} else {
							v61 = v142;
							break 'b3;
						}
					} else {
						v61 = v125;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibcc473374aa3da9b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v153: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v163: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v164: u64;
	let mut v143: u32;
	let mut v167: u64;
	let mut v174: u64;
	let mut v172: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v138 = (v137.count_ones() as u64);
				v140 = v90.wrapping_add(((v138 as u32)));
				v141 = any(&v5);
				if v141 {
					v143 = v89.wrapping_add(8u32);
					if v141 {
						if ((v143 < v81)) {
							(v89, v90) = (v143, v140);
							continue 'l15;
						} else {
							v94 = v140;
							break 'b16;
						}
					} else {
						v94 = v140;
						break 'b16;
					}
				} else {
					v94 = v140;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v153 = v106;
			break 'b22;
		} else {
			v153 = v42;
			break 'b22;
		}
	}
	'b28: {
		v154 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v153, 2u32);
		v156 = v83.wrapping_add(((v154 as u32)));
		v158 = v156.wrapping_add(v94.wrapping_mul(v103));
		if ((v158 < v42)) {
			v163 = v158;
			break 'b28;
		} else {
			v163 = v42;
			break 'b28;
		}
	}
	'b35: {
		v164 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v163, 8u32);
		if ((v103 >= 8u32)) {
			v167 = (!0u64);
			v174 = v167;
			break 'b35;
		} else {
			v172 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v174 = v172;
			break 'b35;
		}
	}
	return ((v164 & v174));
}

/// `ranged_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibce8d9789ecfdf83(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = if6ea155acfb732b7(cx, fp.wrapping_add(3072), v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = if6ea155acfb732b7(cx, fp.wrapping_add(3072), v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v75 = if6ea155acfb732b7(cx, fp.wrapping_add(3072), v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<2, 4>(cat_w(v78, R([vdupq_n_u32(0); 2]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `made_text`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibce9a288caf8b39e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v3 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), a2));
		v15 = add_r(v14, splat(8u32 as u32));
		v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v15), 1);
		v19 = add_r(v14, splat(12u32 as u32));
		v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v19), 1);
		v24 = ceq_r(v18, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(328u32 as u32), v18);
			v30 = add_r(v29, v22);
			v31 = fla((fp as u64).wrapping_add(3840), 24);
			zrob((fp as u64).wrapping_add(3840), &v26, 24);
			stj_u64(v26, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(3840)).wrapping_add(j as u64 * 24)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(3848), 24);
			stj_u32(v26, v29, |j| (((fp as u64).wrapping_add(3848)).wrapping_add(j as u64 * 24)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(3852), 24);
			stj_u32(v26, v30, |j| (((fp as u64).wrapping_add(3852)).wrapping_add(j as u64 * 24)) as *mut u8);
			v38 = fla((fp as u64).wrapping_add(3856), 24);
			stj_u8(v26, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(3856)).wrapping_add(j as u64 * 24)) as *mut u8);
			v40 = fla((fp as u64).wrapping_add(4608), 24);
			cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(3840), &v26, 24);
			v42 = fla((fp as u64).wrapping_add(1792), 24);
			cpyb((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(4608), &v26, 24);
			cpy(l64(a3), at((fp as u64).wrapping_add(1792), iota(0), 24), &v26, 24);
			v45 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v45;
			break 'b3;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v48;
}

/// `by_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibd07b7f1c783b5a6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 104);
		v12 = (fp as u64).wrapping_add(96);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
			'l3: loop {
				v20 = v10.wrapping_add(80u64);
				v23 = v20.wrapping_add((((v17 as u64)).wrapping_mul(4u64)));
				v24 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v25 = i21b8d9aaa43371f5(cx, fp.wrapping_add(5120), v16, v10, a1, v24);
				v26 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v27 = i21b8d9aaa43371f5(cx, fp.wrapping_add(5120), v16, v10, a2, v26);
				v29 = ne64(v25, v27);
				v30 = and_r(v16, v29);
				v32 = bsl_r(v30, lt64s(v25, v27), v18);
				v33 = orr_r(v19, v30);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v45 = v17.wrapping_add(1u32);
					if v35 {
						v48 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v16, v17, v18, v19) = (v34, v45, v32, v33);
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
			(v37, v38) = (v5, splat(if v9 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v0, v37);
	return bsl_r(v39, clt_r(a1, a2), v38);
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibd0b94478b16fba9(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v12: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v153: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v170: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v190: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v207: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v221: R<2>;
	let mut v227: u32;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v244: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v264: u32;
	let mut v270: u32;
	let mut v271: u64;
	let mut v273: u32;
	let mut v274: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v281: u32;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<2>;
	let mut v301: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v332: R<2>;
	let mut v338: u32;
	let mut v344: u32;
	let mut v345: u64;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<2>;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v392: u32;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v398: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: R<2>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v12);
	v65 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v12, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v12, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v12, v109);
			v111 = bic_r(v12, v110);
			v112 = any(&v111);
			if v112 {
				'b12: {
					v114 = v79.wrapping_add(20u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v115.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v122 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v123 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v111, v62, v122);
						v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v126 = 320u32.wrapping_add(v125);
						v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
						v133 = v130;
						break 'b12;
					} else {
						v133 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v135 = clt_r(v102, splat(v133 as u32));
					v136 = and_r(v111, v135);
					v137 = any(&v136);
					if v137 {
						v139 = v76.wrapping_add(8u64);
						v140 = (((v139 as u64)) as *const u32).read_unaligned();
						v141 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v136, v62, v140);
						v142 = (((v139 as u64)) as *const u32).read_unaligned();
						v143 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v136, v62, v142);
						v145 = (((v143.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v147 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v147, 1, v136, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v153 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v153.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v159 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v111, v62, v159);
						v162 = (((v160.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v163 = 320u32.wrapping_add(v162);
						v165 = (((v160.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v167 = v163.wrapping_sub(v165).checked_div(4u32).unwrap_or(0);
						v170 = v167;
						break 'b18;
					} else {
						v170 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v172 = clt_r(v102, splat(v170 as u32));
					v173 = and_r(v111, v172);
					v174 = any(&v173);
					if v174 {
						v176 = v76.wrapping_add(12u64);
						v177 = (((v176 as u64)) as *const u32).read_unaligned();
						v178 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v173, v62, v177);
						v179 = (((v176 as u64)) as *const u32).read_unaligned();
						v180 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v173, v62, v179);
						v182 = (((v180.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v184 = add_r(splat(v182 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v178 as u64))) as *mut u8, v184, 1, v173, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v190 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v190.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v196 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v197 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v111, v62, v196);
						v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v200 = 320u32.wrapping_add(v199);
						v202 = (((v197.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v204 = v200.wrapping_sub(v202).checked_div(4u32).unwrap_or(0);
						v207 = v204;
						break 'b24;
					} else {
						v207 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v209 = clt_r(v102, splat(v207 as u32));
					v210 = and_r(v111, v209);
					v211 = any(&v210);
					if v211 {
						v213 = v76.wrapping_add(16u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v210, v62, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v210, v62, v216);
						v219 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v221 = add_r(splat(v219 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v215 as u64))) as *mut u8, v221, 1, v210, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v227 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v227.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v233 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v234 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v111, v62, v233);
						v236 = (((v234.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v237 = 320u32.wrapping_add(v236);
						v239 = (((v234.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v241 = v237.wrapping_sub(v239).checked_div(4u32).unwrap_or(0);
						v244 = v241;
						break 'b30;
					} else {
						v244 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v246 = clt_r(v102, splat(v244 as u32));
					v247 = and_r(v111, v246);
					v248 = any(&v247);
					if v248 {
						v250 = v76.wrapping_add(20u64);
						v251 = (((v250 as u64)) as *const u32).read_unaligned();
						v252 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v247, v62, v251);
						v253 = (((v250 as u64)) as *const u32).read_unaligned();
						v254 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v247, v62, v253);
						v256 = (((v254.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v258 = add_r(splat(v256 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v252 as u64))) as *mut u8, v258, 1, v247, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v264 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v264.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v270 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v271 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v111, v62, v270);
						v273 = (((v271.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v274 = 320u32.wrapping_add(v273);
						v276 = (((v271.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v278 = v274.wrapping_sub(v276).checked_div(4u32).unwrap_or(0);
						v281 = v278;
						break 'b36;
					} else {
						v281 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v283 = clt_r(v102, splat(v281 as u32));
					v284 = and_r(v111, v283);
					v285 = any(&v284);
					if v285 {
						v287 = v76.wrapping_add(24u64);
						v288 = (((v287 as u64)) as *const u32).read_unaligned();
						v289 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v284, v62, v288);
						v290 = (((v287 as u64)) as *const u32).read_unaligned();
						v291 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v284, v62, v290);
						v293 = (((v291.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v295 = add_r(splat(v293 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v289 as u64))) as *mut u8, v295, 1, v284, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v301 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v301.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v307 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v308 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v111, v62, v307);
						v310 = (((v308.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v311 = 320u32.wrapping_add(v310);
						v313 = (((v308.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v315 = v311.wrapping_sub(v313).checked_div(4u32).unwrap_or(0);
						v318 = v315;
						break 'b42;
					} else {
						v318 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v320 = clt_r(v102, splat(v318 as u32));
					v321 = and_r(v111, v320);
					v322 = any(&v321);
					if v322 {
						v324 = v76.wrapping_add(28u64);
						v325 = (((v324 as u64)) as *const u32).read_unaligned();
						v326 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v321, v62, v325);
						v327 = (((v324 as u64)) as *const u32).read_unaligned();
						v328 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v321, v62, v327);
						v330 = (((v328.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v332 = add_r(splat(v330 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v326 as u64))) as *mut u8, v332, 1, v321, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v338 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v338.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v344 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v345 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v111, v62, v344);
						v347 = (((v345.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v348 = 320u32.wrapping_add(v347);
						v350 = (((v345.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v352 = v348.wrapping_sub(v350).checked_div(4u32).unwrap_or(0);
						v355 = v352;
						break 'b48;
					} else {
						v355 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v357 = clt_r(v102, splat(v355 as u32));
					v358 = and_r(v111, v357);
					v359 = any(&v358);
					if v359 {
						v361 = v76.wrapping_add(32u64);
						v362 = (((v361 as u64)) as *const u32).read_unaligned();
						v363 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v358, v62, v362);
						v364 = (((v361 as u64)) as *const u32).read_unaligned();
						v365 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v358, v62, v364);
						v367 = (((v365.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v369 = add_r(splat(v367 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v363 as u64))) as *mut u8, v369, 1, v358, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v375 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v375.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v381 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v382 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v111, v62, v381);
						v384 = (((v382.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v385 = 320u32.wrapping_add(v384);
						v387 = (((v382.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v389 = v385.wrapping_sub(v387).checked_div(4u32).unwrap_or(0);
						v392 = v389;
						break 'b54;
					} else {
						v392 = 0u32;
						break 'b54;
					}
				}
				v394 = clt_r(v102, splat(v392 as u32));
				v395 = and_r(v111, v394);
				v396 = any(&v395);
				if v396 {
					v398 = v76.wrapping_add(36u64);
					v399 = (((v398 as u64)) as *const u32).read_unaligned();
					v400 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v395, v62, v399);
					v401 = (((v398 as u64)) as *const u32).read_unaligned();
					v402 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v395, v62, v401);
					v404 = (((v402.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v406 = add_r(splat(v404 as u32), mul_r(splat(4u32 as u32), v102));
					stg_u32_o((0u64.wrapping_add((v400 as u64))) as *mut u8, v406, 1, v395, splat(0u32 as u32));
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

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibd3184c6768b5edc(cx: Cx) {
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
	i1079c53a2605ed8f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibd5e5ad526c3585a(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i81472c7df5287549(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdc4fd8f021eb6a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = if0fcf029cfed7a2f(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = id3eed6c921d82dae(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdc5dc726e9dcc6f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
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
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `plan_lines_list_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibde6767b73bec15e(cx: Cx) {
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
	i968a2ef4fb7a9a14(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibde940d79adeff08(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = i837982c5c7feaec9(cx, fp.wrapping_add(2560), v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `sk_group_remove`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdecb41cb4230024(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<2>, a7: u32, a8: u64) {
	let mut v8: R<2>;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v90: R<4>;
	let mut v94: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v168: bool;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v152: R<2>;
	let mut v176: u64;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v192: R<2>;
	v8 = k;
	v30 = a4.wrapping_add(40u32);
	v34 = (((a3.wrapping_add(((v30.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		return ;
	} else {
		v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v39 != 3u64)) {
			'b9: {
				v43 = ceq_r(a6, splat(0u32 as u32));
				v44 = and_r(v8, v43);
				v45 = any(&v44);
				if v45 {
					i95f29d71a2ae5864(cx, fp.wrapping_add(9728), v44, a0, a1, a2, a3, a4, a5, 0u32, v34);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v47 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v47 < ((v34 as u64)))) {
					v56 = (v47 as u32);
					v59 = v56;
					break 'b10;
				} else {
					v59 = v34;
					break 'b10;
				}
			}
			(v61, v62) = (v8, a6);
			'l11: loop {
				'b16: {
					v63 = any(&v61);
					if v63 {
						v72 = clt_r(v62, splat(v59 as u32));
						v73 = and_r(v61, v72);
						v74 = any(&v73);
						if v74 {
							'b21: {
								v77 = ieb17f86f3b8f7ff3(cx, fp.wrapping_add(11264), v73, a3, splat(v30 as u32), v62, splat(1u32 as u32));
								v79 = lo::<2, 4>(v77);
								v80 = ice5c53a057b9ff1e(cx, fp.wrapping_add(19456), v73, a1, splat(a2 as u32), v79);
								v81 = fla((fp as u64).wrapping_add(16128), 80);
								v82 = (l64(a1)[first(&v73) & 7] as u64);
								v84 = eq64(a1, splat64(v82 as u64));
								v85 = bic_r(v73, v84);
								v86 = any(&v85);
								if v86 {
									ie17eb43b034c4e90(cx, fp.wrapping_add(19456), v73, a1, v80);
									v90 = fla((fp as u64).wrapping_add(28160), 80);
									cpyb((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(28160), &v73, 80);
									break 'b21;
								} else {
									i80cee7536588d98e(cx, fp.wrapping_add(19456), v73, v82, v80);
									v94 = fla((fp as u64).wrapping_add(28160), 80);
									cpyb((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(28160), &v73, 80);
									break 'b21;
								}
							}
							v97 = i4ca4a3de8ce972be(cx, fp.wrapping_add(19456), v73, v81, v79, splat(a5 as u32));
							v99 = i89fdf90122eac139(cx, fp.wrapping_add(10752), v73, 0u64, 0u32, v97);
							v100 = a0.wrapping_add(336u64);
							v103 = lo::<2, 4>(and_r(shr64(v99, (8u64 as u32) % 64), splat64(255u64 as u64)));
							v106 = add64(splat64(v100 as u64), mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v109 = eq64(and_r(v99, splat64(1u64 as u64)), splat64(0u64 as u64));
							v110 = bic_r(v73, v109);
							{ let a = at(0u64.wrapping_add((v100 as u64)), v103, 4); let xs = words2(sub_r(R([vdupq_n_u32(0); 2]), bsl_r(v110, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 8]; let b = bits(&v73); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v115 = a0.wrapping_add(51536u64);
							v117 = lo::<2, 4>(shr64(v99, (56u64 as u32) % 64));
							v119 = orr_r(shl64(v99, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v121, v122, v123) = (v73, v119, splat(0u32 as u32));
							'l23: loop {
								'b32: {
									v124 = any(&v121);
									if v124 {
										v141 = eq64(and_r(v122, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v142 = and_r(v121, v141);
										v143 = any(&v142);
										if v143 {
											v147 = bsl_w(v142, shl64(v122, (1u64 as u32) % 64), v122);
											v149 = bsl_r(v142, add_r(v123, splat(1u32 as u32)), v123);
											(v121, v122, v123) = (v142, v147, v149);
											continue 'l23;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v126 = add_r(v123, splat(1u32 as u32));
								v127 = mul_r(v117, splat(32u32 as u32));
								v129 = clt_r(v126, splat(32u32 as u32));
								v130 = bic_r(v73, v129);
								i408c1bfd51a8c049(cx, fp.wrapping_add(9728), v73, add64(splat64(v115 as u64), mul64(cat_w(sub_r(add_r(v127, bsl_r(v130, splat(32u32 as u32), v126)), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));
								if v74 {
									v152 = add_r(v62, splat(a7 as u32));
									(v61, v62) = (v73, v152);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v67 = ceq_r(a6, splat(0u32 as u32));
					v68 = and_r(v8, v67);
					v69 = any(&v68);
					if v69 {
						(((a0 as u64)) as *mut u64).write_unaligned(v47.wrapping_sub(((v59 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b29: {
					if ((v59 != 0u32)) {
						(v166, v167) = (v8, a6);
						'l28: loop {
							v168 = any(&v166);
							if v168 {
								v171 = clt_r(v167, splat(256u32 as u32));
								v172 = and_r(v166, v171);
								v173 = any(&v172);
								if v173 {
									'b41: {
										v176 = a0.wrapping_add(80u64);
										v178 = add64(splat64(v176 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
										v179 = ld_u8((0u64.wrapping_add((v176 as u64))) as *const u8, ix_on(v172, v167), 1);
										v182 = cle_r(v179, splat(32u32 as u32));
										v183 = and_r(v172, v182);
										v184 = any(&v183);
										if v184 {
											v187 = i542e9ec2627063fc(cx, fp.wrapping_add(9728), v183, a0, v167);
											{ let i = words2(v167); stj_u8(v183, v187, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b41;
										} else {
											break 'b41;
										}
									}
									if v173 {
										v192 = add_r(v167, splat(a7 as u32));
										(v166, v167) = (v172, v192);
										continue 'l28;
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
					} else {
						break 'b29;
					}
				}
				return ;
			}
		}
	}
}

/// `phase_encsum`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdf67044989813fb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v55: u64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	v0 = k;
	v8 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v9 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v10 = add64(a0, splat64(344u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v13); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v15 = add64(a0, splat64(248u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i1c571f2936ee9de6(cx, fp.wrapping_add(14336), v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((fp as u64).wrapping_add(12544), 4);
			v55 = (fp as u64).wrapping_add(12544);
			v26 = (l64(v15)[first(&v22) & 7] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				i0918c6f36dce9b7a(cx, fp.wrapping_add(14336), v22, v15, v14, v8, v12);
				v34 = fla((fp as u64).wrapping_add(19456), 4);
				cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			} else {
				i80917ef045d8284d(cx, fp.wrapping_add(14336), v22, v26, v14, v8, v12);
				v38 = fla((fp as u64).wrapping_add(19456), 4);
				cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			}
		}
		v41 = fla((fp as u64).wrapping_add(14336), 104);
		cpy(at((fp as u64).wrapping_add(14336), iota(0), 104), l64(v15), &v22, 104);
		v43 = fla((fp as u64).wrapping_add(14376), 104);
		v44 = ld_u32(((fp as u64).wrapping_add(14376)) as *const u8, iota(0), 104);
		v45 = fla((fp as u64).wrapping_add(14432), 104);
		v46 = ld_u32(((fp as u64).wrapping_add(14432)) as *const u8, iota(0), 104);
		i74685e226d94066e(cx, fp.wrapping_add(14336), v22, a0, v55, add_r(v44, mul_r(add_r(mul_r(add_r(mul_r(v14, v46), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `ungiven_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe3118148232e912(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u32;
	let mut v46: R<2>;
	let mut v50: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v57: u64;
	let mut v63: i32;
	let mut v64: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v101: R<2>;
	let mut v88: u32;
	let mut v103: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v127: u32;
	'b3: {
		v4 = k;
		v18 = i1ddf45c4ddd01ca0(cx, fp.wrapping_add(17920), v4, a0, a1, a2);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			v24 = fla((fp as u64).wrapping_add(14592), 80);
			i80cee7536588d98e(cx, fp.wrapping_add(17920), v21, a0, v18);
			v26 = fla((fp as u64).wrapping_add(26624), 80);
			cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v21, 80);
			v28 = ifd618e98b2cfcf45(cx, fp.wrapping_add(17920), v21, splat64(a0 as u64), splat(a1 as u32), v18, v24, a2);
			v29 = bsl_r(v21, v28, v19);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v19;
			break 'b3;
		}
	}
	'b8: {
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 2]));
		v35 = and_r(v4, v34);
		v36 = bic_r(v4, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v42 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v40 < v42)) {
					v50 = v40;
					break 'b9;
				} else {
					v50 = v42;
					break 'b9;
				}
			}
			'b14: {
				if v37 {
					if ((0u32 < v50)) {
						(v52, v53, v54, v55) = (v36, 0u32, splat(0u32 as u32), v35);
						'l15: loop {
							'b22: {
								v57 = (((base_on(&v52, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v63 = (((base_on(&v52, (a3.wrapping_add(((v57.wrapping_add(((4u32.wrapping_mul(v53) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v64 = (v63 > (0i64 as i32));
								if v64 {
									v76 = i05b5487f93c6807e(cx, fp.wrapping_add(8192), v52, a0, a1, a2, a3, v53, a4);
									v77 = bsl_r(v52, v76, splat(if v64 { u32::MAX } else { 0 }));
									v80 = v77;
									break 'b22;
								} else {
									v80 = splat(if v64 { u32::MAX } else { 0 });
									break 'b22;
								}
							}
							v81 = v80;
							v82 = and_r(v52, v81);
							v83 = bsl_r(v82, splat(0u32 as u32), v54);
							v84 = orr_r(v55, v82);
							v85 = bic_r(v52, v84);
							v86 = any(&v85);
							if v86 {
								v88 = v53.wrapping_add(1u32);
								if v86 {
									if ((v88 < v50)) {
										(v52, v53, v54, v55) = (v85, v88, v83, v84);
										continue 'l15;
									} else {
										(v66, v67) = (v84, v83);
										break 'b14;
									}
								} else {
									(v66, v67) = (v84, v83);
									break 'b14;
								}
							} else {
								(v66, v67) = (v84, v83);
								break 'b14;
							}
						}
					} else {
						(v66, v67) = (v35, splat(0u32 as u32));
						break 'b14;
					}
				} else {
					(v66, v67) = (v35, splat(0u32 as u32));
					break 'b14;
				}
			}
			v68 = bic_r(v36, v66);
			v69 = any(&v68);
			if v69 {
				'b25: {
					if ((a5 != 0u64)) {
						'b30: {
							if v69 {
								if ((0u32 < a4)) {
									v103 = 0u32;
									'l33: loop {
										v104 = i1ddf45c4ddd01ca0(cx, fp.wrapping_add(17920), v68, a0, a1, a2);
										v105 = fla((fp as u64).wrapping_add(14592), 80);
										i80cee7536588d98e(cx, fp.wrapping_add(17920), v68, a0, v104);
										v107 = fla((fp as u64).wrapping_add(26624), 80);
										cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v68, 80);
										v109 = i4ca4a3de8ce972be(cx, fp.wrapping_add(17920), v68, v105, a2, splat(v103 as u32));
										id97c77068fe33fd1(cx, fp.wrapping_add(8192), v68, a5, a6, v103, v109);
										if v69 {
											v127 = v103.wrapping_add(1u32);
											if v69 {
												if ((v127 < a4)) {
													v103 = v127;
													continue 'l33;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							} else {
								break 'b30;
							}
						}
						v113 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v114 = mul_r(splat(4u32 as u32), a6);
						stg_u32_o((0u64.wrapping_add((v113 as u64)).wrapping_add((a5 as u64))) as *mut u8, v114, 1, v68, splat((-1i64 as i32) as u32));
						i331b096e408980a9(cx, fp.wrapping_add(9728), v68, a5, a6, (-1i64 as i32));
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v101 = bsl_r(v68, splat(1u32 as u32), v67);
				v46 = v101;
				break 'b8;
			} else {
				v46 = v67;
				break 'b8;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v46;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe7c09c20e849bc5(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	iacfda68b67cd9750(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `runs_net`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe87b89617369067(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32_o(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v1);
			v19 = idb703380005cb876(cx, fp.wrapping_add(1024), v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = id27ea51dbe20bbb0(cx, fp.wrapping_add(0), v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf4508d063d9dc3b(cx: Cx) {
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
	i1a296163d0520b13(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

