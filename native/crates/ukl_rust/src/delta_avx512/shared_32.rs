//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ff6e3ff23af5cfa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v57: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: u64;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: u64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v178: i64;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v276: i64;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v314: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v374: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v347: i64;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: R<2>;
	let mut v409: i64;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v600: i64;
	let mut v601: R<2>;
	let mut v602: i64;
	let mut v604: i64;
	let mut v605: R<2>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v613: bool;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v460: bool;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: u32;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v473: i64;
	let mut v474: R<2>;
	let mut v475: i64;
	let mut v477: i64;
	let mut v478: R<2>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v583: i64;
	let mut v584: R<2>;
	let mut v585: i64;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v643: i64;
	let mut v644: R<2>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v519: i64;
	let mut v520: R<2>;
	let mut v521: i64;
	let mut v523: i64;
	let mut v524: R<2>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v532: bool;
	let mut v661: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v562: i64;
	let mut v563: R<2>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v580: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v53 = ieeb8555bc68bdc3d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if v53 {
			v55 = ic5eaaa8828b41518(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i269942f7fcee0bd1(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v11);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v94, a0, v79);
								v103 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i5c0ae6587dee0c4f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v112, a0, a2, v79);
									v117 = bsl_r(v112, v116, v79);
									(v78, v79, v80, v81) = (v112, v117, v111, v109);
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
							v121 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v122 = orr_r(v67, v89);
							(v125, v126) = (v122, v121);
							break 'b19;
						} else {
							(v125, v126) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v127 = bic_r(v86, v125);
					v128 = any(&v127);
					if v128 {
						'b24: {
							v130 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v127, a0, v85, 29u32);
							v132 = cne_r(v130, splat(4294967295u32 as u32));
							v133 = and_r(v127, v132);
							v134 = any(&v133);
							if v134 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v85)[last(&v133)] as u32));
								v138 = bsl_r(v133, splat(6u32 as u32), v126);
								v139 = orr_r(v125, v133);
								(v142, v143) = (v139, v138);
								break 'b24;
							} else {
								(v142, v143) = (v125, v126);
								break 'b24;
							}
						}
						v144 = bic_r(v127, v142);
						v145 = any(&v144);
						if v145 {
							'b29: {
								v147 = i16bccf5d687a364b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v144, a0, a2, 28u32);
								v149 = cne_r(v147, splat(4294967295u32 as u32));
								v150 = and_r(v144, v149);
								v151 = any(&v150);
								if v151 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v155 = bsl_r(v150, splat(7u32 as u32), v143);
									v156 = orr_r(v142, v150);
									(v159, v160) = (v156, v155);
									break 'b29;
								} else {
									(v159, v160) = (v142, v143);
									break 'b29;
								}
							}
							v161 = bic_r(v144, v159);
							v162 = any(&v161);
							if v162 {
								v164 = (cx.fp as u64).wrapping_add(1792);
								v165 = ie5bcb94567375ef2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v161, a0, v85, v164, a3);
								v167 = cne_r(v165, splat(4294967295u32 as u32));
								v168 = and_r(v161, v167);
								v169 = bsl_r(v168, v165, v160);
								v170 = orr_r(v159, v168);
								v171 = bic_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b36: {
										v175 = a0.wrapping_add(176u64);
										v176 = (((v175 as u64)) as *const i64).read_unaligned();
										v177 = (a2 as i64);
										v178 = (((v164 as u64)) as *const i64).read_unaligned();
										i1bd4e8fce911cd63(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a1, 0u32, splat64(v176 as u64), splat64(v177 as u64), splat64(v178 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v180 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a0, v85, 30u32);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v171, v182);
										v184 = any(&v183);
										if v184 {
											v187 = id998118867908052(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v183, a0, a1, a2, (-1i64 as i32), v180, a3);
											v189 = cne_r(v187, splat(4294967295u32 as u32));
											v190 = and_r(v183, v189);
											v191 = bsl_r(v190, v187, v169);
											v192 = orr_r(v170, v190);
											(v195, v196) = (v192, v191);
											break 'b36;
										} else {
											(v195, v196) = (v170, v169);
											break 'b36;
										}
									}
									v197 = bic_r(v171, v195);
									v198 = any(&v197);
									if v198 {
										v200 = i16bccf5d687a364b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v197, a0, a2, 27u32);
										v202 = ceq_r(v200, splat(4294967295u32 as u32));
										v203 = and_r(v197, v202);
										v204 = bsl_r(v203, splat(4294967295u32 as u32), v196);
										v205 = orr_r(v195, v203);
										v206 = bic_r(v197, v205);
										v207 = any(&v206);
										if v207 {
											'b43: {
												v210 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v206, a0, v200);
												v213 = cne_r(and_r(v210, splat(65535u32 as u32)), splat(23u32 as u32));
												v214 = and_r(v206, v213);
												v215 = any(&v214);
												if v215 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v200)[last(&v214)] as u32));
													v219 = bsl_r(v214, splat(8u32 as u32), v204);
													v220 = orr_r(v205, v214);
													(v223, v224) = (v220, v219);
													break 'b43;
												} else {
													(v223, v224) = (v205, v204);
													break 'b43;
												}
											}
											v225 = bic_r(v206, v223);
											v226 = any(&v225);
											if v226 {
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = (((v71 as u64)) as *const u64).read_unaligned();
												v230 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v225, v228, v73, v229, v200);
												(v233, v234, v235, v236, v237) = (v225, v230, v223, splat((0i64 as i32) as u32), v224);
												'l46: loop {
													'b51: {
														v238 = any(&v233);
														if v238 {
															v246 = cne_r(v234, splat(4294967295u32 as u32));
															v247 = and_r(v233, v246);
															v248 = any(&v247);
															if v248 {
																'b56: {
																	v251 = i034954b7063952bb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v247, a0, v234);
																	v253 = ceq_r(v251, R([vdupq_n_u32(0); 1]));
																	v254 = and_r(v247, v253);
																	v255 = bic_r(v247, v254);
																	v256 = bic_r(v255, v235);
																	v257 = any(&v256);
																	if v257 {
																		'b57: {
																			v260 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v256, a0, v234);
																			v261 = and_r(v260, splat(65535u32 as u32));
																			v263 = ceq_r(v261, splat(25u32 as u32));
																			v264 = and_r(v256, v263);
																			v265 = bic_r(v256, v263);
																			v266 = any(&v264);
																			if v266 {
																				v276 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v277 = i9640d3462cb8a457(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v264, a0, a1, a2, v236, v276, v234, a3);
																				v279 = cne_r(v277, splat(4294967295u32 as u32));
																				v280 = and_r(v264, v279);
																				v281 = bsl_r(v280, v277, v237);
																				v282 = orr_r(v235, v280);
																				(v285, v286) = (v281, v282);
																				break 'b57;
																			} else {
																				(v285, v286) = (v237, v235);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v287 = any(&v265);
																			if v287 {
																				'b67: {
																					v290 = ceq_r(v261, splat(26u32 as u32));
																					v291 = and_r(v265, v290);
																					v292 = bic_r(v265, v290);
																					v293 = any(&v291);
																					if v293 {
																						'b68: {
																							v305 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v291, a0, v234, 33u32);
																							v307 = ceq_r(v305, splat(4294967295u32 as u32));
																							v308 = and_r(v291, v307);
																							v309 = any(&v308);
																							if v309 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v308)] as u32));
																								v317 = bsl_r(v308, splat(9u32 as u32), v285);
																								v318 = orr_r(v286, v308);
																								(v321, v322) = (v318, v317);
																								break 'b68;
																							} else {
																								(v321, v322) = (v286, v285);
																								break 'b68;
																							}
																						}
																						v323 = bic_r(v291, v254);
																						v324 = bic_r(v323, v321);
																						v325 = any(&v324);
																						if v325 {
																							'b80: {
																								v327 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v324, a0, v305);
																								v330 = cne_r(and_r(v327, splat(65535u32 as u32)), splat(25u32 as u32));
																								v331 = and_r(v324, v330);
																								v332 = any(&v331);
																								if v332 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v305)[last(&v331)] as u32));
																									v336 = bsl_r(v331, splat(10u32 as u32), v322);
																									v337 = orr_r(v321, v331);
																									(v340, v341) = (v337, v336);
																									break 'b80;
																								} else {
																									(v340, v341) = (v321, v322);
																									break 'b80;
																								}
																							}
																							v342 = bic_r(v324, v254);
																							v343 = bic_r(v342, v340);
																							v344 = any(&v343);
																							if v344 {
																								v347 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v348 = i9640d3462cb8a457(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v343, a0, a1, a2, v236, v347, v305, a3);
																								v350 = cne_r(v348, splat(4294967295u32 as u32));
																								v351 = and_r(v343, v350);
																								v352 = bsl_r(v351, v348, v341);
																								v353 = orr_r(v340, v351);
																								(v312, v313) = (v352, v353);
																								break 'b67;
																							} else {
																								(v312, v313) = (v341, v340);
																								break 'b67;
																							}
																						} else {
																							(v312, v313) = (v322, v321);
																							break 'b67;
																						}
																					} else {
																						(v312, v313) = (v285, v286);
																						break 'b67;
																					}
																				}
																				v314 = any(&v292);
																				if v314 {
																					'b79: {
																						v357 = ceq_r(v261, splat(27u32 as u32));
																						v358 = and_r(v292, v357);
																						v359 = bic_r(v292, v357);
																						v360 = any(&v358);
																						if v360 {
																							'b81: {
																								v363 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v358, a0, v234, 35u32);
																								v365 = ceq_r(v363, splat(4294967295u32 as u32));
																								v366 = and_r(v358, v365);
																								v367 = any(&v366);
																								if v367 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v366)] as u32));
																									v377 = bsl_r(v366, splat(11u32 as u32), v312);
																									v378 = orr_r(v313, v366);
																									(v381, v382) = (v378, v377);
																									break 'b81;
																								} else {
																									(v381, v382) = (v313, v312);
																									break 'b81;
																								}
																							}
																							v383 = bic_r(v358, v254);
																							v384 = bic_r(v383, v381);
																							v385 = any(&v384);
																							if v385 {
																								'b90: {
																									v387 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v384, a0, v234, 36u32);
																									v389 = ceq_r(v387, splat(4294967295u32 as u32));
																									v390 = bic_r(v384, v389);
																									v391 = any(&v390);
																									if v391 {
																										v394 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v390, a0, v387);
																										v396 = bsl_r(v390, and_r(v394, splat(65535u32 as u32)), splat(0u32 as u32));
																										v399 = v396;
																										break 'b90;
																									} else {
																										v399 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v400 = ceq_r(v399, splat(31u32 as u32));
																									v402 = orr_r(v400, ceq_r(v399, splat(32u32 as u32)));
																									v403 = v402;
																									v404 = and_r(v384, v403);
																									v405 = any(&v404);
																									if v405 {
																										v407 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v404, a0, v363);
																										v409 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v411 = bsl_r(v404, eq64(v407, splat64(v409 as u64)), v402);
																										v414 = v411;
																										break 'b93;
																									} else {
																										v414 = v402;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v415 = v414;
																									v416 = and_r(v384, v415);
																									v417 = any(&v416);
																									if v417 {
																										'b99: {
																											v419 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v416, a0, v234, 34u32);
																											v421 = ceq_r(v419, splat(4294967295u32 as u32));
																											v422 = and_r(v416, v421);
																											v423 = any(&v422);
																											if v423 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v422)] as u32));
																												v435 = bsl_r(v422, splat(12u32 as u32), v382);
																												v436 = orr_r(v381, v422);
																												(v439, v440) = (v436, v435);
																												break 'b99;
																											} else {
																												(v439, v440) = (v381, v382);
																												break 'b99;
																											}
																										}
																										v441 = bic_r(v416, v254);
																										v442 = bic_r(v441, v439);
																										v443 = any(&v442);
																										if v443 {
																											'b111: {
																												v445 = v400;
																												v446 = and_r(v442, v445);
																												v447 = bic_r(v442, v445);
																												v448 = any(&v446);
																												if v448 {
																													'b114: {
																														v451 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v446, a0, v387, 39u32);
																														v453 = ceq_r(v451, splat(4294967295u32 as u32));
																														v454 = and_r(v446, v453);
																														v455 = any(&v454);
																														if v455 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v454)] as u32));
																															v463 = bsl_r(v454, splat(16u32 as u32), v440);
																															v464 = orr_r(v439, v454);
																															(v467, v468) = (v464, v463);
																															break 'b114;
																														} else {
																															(v467, v468) = (v439, v440);
																															break 'b114;
																														}
																													}
																													v469 = bic_r(v446, v254);
																													v470 = bic_r(v469, v467);
																													v471 = any(&v470);
																													if v471 {
																														v473 = (((v175 as u64)) as *const i64).read_unaligned();
																														v474 = sx64(v236);
																														v475 = ((-1i64 as i32) as i64);
																														v477 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v478 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v451);
																														i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a1, 1u32, v473, v177, v474, v475, v477, v478);
																														v480 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v387, 30u32);
																														v482 = cne_r(v480, splat(4294967295u32 as u32));
																														v483 = and_r(v470, v482);
																														v484 = any(&v483);
																														if v484 {
																															v487 = iac9773591133e8a6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v483, a0, a1, a2, v236, v480, a3);
																															v489 = cne_r(v487, splat(4294967295u32 as u32));
																															v490 = and_r(v483, v489);
																															v491 = bsl_r(v490, v487, v468);
																															v492 = orr_r(v467, v490);
																															(v458, v459) = (v491, v492);
																															break 'b111;
																														} else {
																															(v458, v459) = (v468, v467);
																															break 'b111;
																														}
																													} else {
																														(v458, v459) = (v468, v467);
																														break 'b111;
																													}
																												} else {
																													(v458, v459) = (v440, v439);
																													break 'b111;
																												}
																											}
																											'b123: {
																												v460 = any(&v447);
																												if v460 {
																													'b127: {
																														v495 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v447, a0, v387, 35u32);
																														v497 = ceq_r(v495, splat(4294967295u32 as u32));
																														v498 = and_r(v447, v497);
																														v499 = any(&v498);
																														if v499 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v498)] as u32));
																															v509 = bsl_r(v498, splat(17u32 as u32), v458);
																															v510 = orr_r(v459, v498);
																															(v513, v514) = (v510, v509);
																															break 'b127;
																														} else {
																															(v513, v514) = (v459, v458);
																															break 'b127;
																														}
																													}
																													v515 = bic_r(v447, v254);
																													v516 = bic_r(v515, v513);
																													v517 = any(&v516);
																													if v517 {
																														v519 = (((v175 as u64)) as *const i64).read_unaligned();
																														v520 = sx64(v236);
																														v521 = ((-1i64 as i32) as i64);
																														v523 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v524 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a0, v495);
																														i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a1, 1u32, v519, v177, v520, v521, v523, v524);
																														(v528, v529, v530, v531) = (v516, splat(0u32 as u32), v514, v513);
																														'l135: loop {
																															v532 = any(&v528);
																															if v532 {
																																v535 = clt_r(v529, splat(2u32 as u32));
																																v536 = and_r(v528, v535);
																																v537 = any(&v536);
																																if v537 {
																																	'b144: {
																																		v541 = ceq_r(v529, splat(0u32 as u32));
																																		v542 = bic_r(v536, v541);
																																		v544 = (words1(bsl_r(v542, splat(36u32 as u32), splat(34u32 as u32)))[first(&v536) & 15] as u32);
																																		v545 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v536, a0, v387, v544);
																																		v547 = ceq_r(v545, splat(4294967295u32 as u32));
																																		v548 = and_r(v536, v547);
																																		v549 = any(&v548);
																																		if v549 {
																																			(((a3 as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v548)] as u32));
																																			v553 = bsl_r(v548, splat(18u32 as u32), v530);
																																			v554 = orr_r(v531, v548);
																																			(v557, v558) = (v554, v553);
																																			break 'b144;
																																		} else {
																																			(v557, v558) = (v531, v530);
																																			break 'b144;
																																		}
																																	}
																																	'b147: {
																																		v559 = bic_r(v536, v557);
																																		v560 = any(&v559);
																																		if v560 {
																																			v562 = (((v175 as u64)) as *const i64).read_unaligned();
																																			v563 = cat_w(v529, R([vdupq_n_u32(0); 1]));
																																			id39fc2926bf6a01f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a1, 2u32, v562, v177, v520, v521, v563, cat_w(v545, R([vdupq_n_u32(0); 1])));
																																			v566 = i16b2a99af9f68113(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a0, a1, v545, a3);
																																			v568 = cne_r(v566, splat(4294967295u32 as u32));
																																			v569 = and_r(v559, v568);
																																			v570 = bsl_r(v569, v566, v558);
																																			v571 = orr_r(v557, v569);
																																			(v574, v575) = (v571, v570);
																																			break 'b147;
																																		} else {
																																			(v574, v575) = (v557, v558);
																																			break 'b147;
																																		}
																																	}
																																	v576 = bic_r(v536, v574);
																																	v577 = any(&v576);
																																	if v577 {
																																		v580 = bsl_r(v576, add_r(v529, splat(1u32 as u32)), v529);
																																		(v528, v529, v530, v531) = (v576, v580, v575, v574);
																																		continue 'l135;
																																	} else {
																																		(v502, v503) = (v574, v575);
																																		break 'b123;
																																	}
																																} else {
																																	(v502, v503) = (v531, v530);
																																	break 'b123;
																																}
																															} else {
																																(v502, v503) = (v531, v530);
																																break 'b123;
																															}
																														}
																													} else {
																														(v502, v503) = (v513, v514);
																														break 'b123;
																													}
																												} else {
																													(v502, v503) = (v459, v458);
																													break 'b123;
																												}
																											}
																											v504 = bic_r(v442, v254);
																											v505 = bic_r(v504, v502);
																											v506 = any(&v505);
																											if v506 {
																												v583 = (((v175 as u64)) as *const i64).read_unaligned();
																												v584 = sx64(v236);
																												v585 = ((-1i64 as i32) as i64);
																												i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a1, 2u32, v583, v177, v584, v585, v585, cat_w(v419, R([vdupq_n_u32(0); 1])));
																												v588 = i16b2a99af9f68113(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a0, a1, v419, a3);
																												v590 = cne_r(v588, splat(4294967295u32 as u32));
																												v591 = and_r(v505, v590);
																												v592 = bsl_r(v591, v588, v503);
																												v593 = orr_r(v502, v591);
																												v594 = bic_r(v505, v593);
																												v596 = bsl_r(v594, add_r(v236, splat((1i64 as i32) as u32)), v236);
																												v597 = orr_r(v254, v594);
																												(v426, v427, v428, v429) = (v597, v593, v596, v592);
																												break 'b98;
																											} else {
																												(v426, v427, v428, v429) = (v254, v502, v236, v503);
																												break 'b98;
																											}
																										} else {
																											(v426, v427, v428, v429) = (v254, v439, v236, v440);
																											break 'b98;
																										}
																									} else {
																										(v426, v427, v428, v429) = (v254, v381, v236, v382);
																										break 'b98;
																									}
																								}
																								v430 = bic_r(v384, v426);
																								v431 = bic_r(v430, v427);
																								v432 = any(&v431);
																								if v432 {
																									v600 = (((v175 as u64)) as *const i64).read_unaligned();
																									v601 = sx64(v428);
																									v602 = ((-1i64 as i32) as i64);
																									v604 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v605 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a0, v363);
																									i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a1, 1u32, v600, v177, v601, v602, v604, v605);
																									(v609, v610, v611, v612) = (v431, splat(0u32 as u32), v429, v427);
																									'l104: loop {
																										v613 = any(&v609);
																										if v613 {
																											v616 = clt_r(v610, splat(2u32 as u32));
																											v617 = and_r(v609, v616);
																											v618 = any(&v617);
																											if v618 {
																												'b124: {
																													v622 = ceq_r(v610, splat(0u32 as u32));
																													v623 = bic_r(v617, v622);
																													v625 = (words1(bsl_r(v623, splat(36u32 as u32), splat(34u32 as u32)))[first(&v617) & 15] as u32);
																													v626 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v617, a0, v234, v625);
																													v628 = ceq_r(v626, splat(4294967295u32 as u32));
																													v629 = and_r(v617, v628);
																													v630 = any(&v629);
																													if v630 {
																														(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v629)] as u32));
																														v634 = bsl_r(v629, splat(12u32 as u32), v611);
																														v635 = orr_r(v612, v629);
																														(v638, v639) = (v635, v634);
																														break 'b124;
																													} else {
																														(v638, v639) = (v612, v611);
																														break 'b124;
																													}
																												}
																												'b134: {
																													v640 = bic_r(v617, v638);
																													v641 = any(&v640);
																													if v641 {
																														v643 = (((v175 as u64)) as *const i64).read_unaligned();
																														v644 = cat_w(v610, R([vdupq_n_u32(0); 1]));
																														id39fc2926bf6a01f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a1, 2u32, v643, v177, v601, v602, v644, cat_w(v626, R([vdupq_n_u32(0); 1])));
																														v647 = i16b2a99af9f68113(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a0, a1, v626, a3);
																														v649 = cne_r(v647, splat(4294967295u32 as u32));
																														v650 = and_r(v640, v649);
																														v651 = bsl_r(v650, v647, v639);
																														v652 = orr_r(v638, v650);
																														(v655, v656) = (v652, v651);
																														break 'b134;
																													} else {
																														(v655, v656) = (v638, v639);
																														break 'b134;
																													}
																												}
																												v657 = bic_r(v617, v655);
																												v658 = any(&v657);
																												if v658 {
																													v661 = bsl_r(v657, add_r(v610, splat(1u32 as u32)), v610);
																													(v609, v610, v611, v612) = (v657, v661, v656, v655);
																													continue 'l104;
																												} else {
																													(v370, v371, v372, v373) = (v426, v656, v655, v428);
																													break 'b79;
																												}
																											} else {
																												(v370, v371, v372, v373) = (v426, v611, v612, v428);
																												break 'b79;
																											}
																										} else {
																											(v370, v371, v372, v373) = (v426, v611, v612, v428);
																											break 'b79;
																										}
																									}
																								} else {
																									(v370, v371, v372, v373) = (v426, v429, v427, v428);
																									break 'b79;
																								}
																							} else {
																								(v370, v371, v372, v373) = (v254, v382, v381, v236);
																								break 'b79;
																							}
																						} else {
																							(v370, v371, v372, v373) = (v254, v312, v313, v236);
																							break 'b79;
																						}
																					}
																					v374 = any(&v359);
																					if v374 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v359)] as u32));
																						v665 = bsl_r(v359, splat(13u32 as u32), v371);
																						v666 = orr_r(v372, v359);
																						(v296, v297, v298, v299) = (v370, v666, v373, v665);
																						break 'b64;
																					} else {
																						(v296, v297, v298, v299) = (v370, v372, v373, v371);
																						break 'b64;
																					}
																				} else {
																					(v296, v297, v298, v299) = (v254, v313, v236, v312);
																					break 'b64;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v254, v286, v236, v285);
																				break 'b64;
																			}
																		}
																		v300 = bic_r(v256, v296);
																		v301 = bic_r(v300, v297);
																		v303 = bsl_r(v301, add_r(v298, splat((1i64 as i32) as u32)), v298);
																		(v269, v270, v271) = (v297, v303, v299);
																		break 'b56;
																	} else {
																		(v269, v270, v271) = (v235, v236, v237);
																		break 'b56;
																	}
																}
																v272 = bic_r(v247, v269);
																v273 = any(&v272);
																if v273 {
																	v669 = ia26685167d72c7ef(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v272, a0, v200, v234);
																	v670 = bsl_r(v272, v669, v234);
																	(v233, v234, v235, v236, v237) = (v272, v670, v269, v270, v271);
																	continue 'l46;
																} else {
																	(v240, v241) = (v269, v271);
																	break 'b51;
																}
															} else {
																(v240, v241) = (v235, v237);
																break 'b51;
															}
														} else {
															(v240, v241) = (v235, v237);
															break 'b51;
														}
													}
													v242 = bic_r(v225, v240);
													v243 = bsl_r(v242, splat(4294967295u32 as u32), v241);
													v61 = v243;
													break 'b3;
												}
											} else {
												v61 = v224;
												break 'b3;
											}
										} else {
											v61 = v204;
											break 'b3;
										}
									} else {
										v61 = v196;
										break 'b3;
									}
								} else {
									v61 = v169;
									break 'b3;
								}
							} else {
								v61 = v160;
								break 'b3;
							}
						} else {
							v61 = v143;
							break 'b3;
						}
					} else {
						v61 = v126;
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

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ffedfe430189248(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, false);
		v14 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v4, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v4, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v4, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v4);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v37);
			v46 = lda_u32(add64(v40, splat64(24u64 as u64)), v37);
			v48 = clt_r(v46, v44);
			v49 = bic_r(v37, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v44);
			v51 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			v52 = fla((cx.fp as u64).wrapping_add(25600), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			v54 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v57 = fla((cx.fp as u64).wrapping_add(32512), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v61 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v62 = add_r(v56, v61);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v37);
			v67 = mul_r(v62, v66);
			v69 = lda_u32(add64(v51, splat64(32u64 as u64)), v37);
			v71 = clt_r(v69, v67);
			v72 = bic_r(v37, v71);
			v75 = bsl_r(v37, add_r(v50, bsl_r(v72, splat(0u32 as u32), v67)), splat(0u32 as u32));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v78;
}

/// `ch_fn_swap`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60209e486a40856e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v19 = lda_u32(add64(a0, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v26 = v22;
			break 'b3;
		} else {
			v24 = iadff19ac506ca056(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60526329c8e4a53f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v142 = id07d4e3c5eda1820(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i605b3e3946963478(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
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
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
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
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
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

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6066b578e1164a1c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v4, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v4, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v4, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v4);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v37);
			v46 = lda_u32(add64(v40, splat64(24u64 as u64)), v37);
			v48 = clt_r(v46, v44);
			v49 = bic_r(v37, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v44);
			v51 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			v52 = fla((cx.fp as u64).wrapping_add(25600), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			v54 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v57 = fla((cx.fp as u64).wrapping_add(32512), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v61 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v62 = add_r(v56, v61);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v37);
			v67 = mul_r(v62, v66);
			v69 = lda_u32(add64(v51, splat64(32u64 as u64)), v37);
			v71 = clt_r(v69, v67);
			v72 = bic_r(v37, v71);
			v75 = bsl_r(v37, add_r(v50, bsl_r(v72, splat(0u32 as u32), v67)), splat(0u32 as u32));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v78;
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6068559692afb0b6(cx: Cx) {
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
	i87fcf2af6cff0788(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_serves`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6084663e4b493c3e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 1]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = i1084d29d491c50e6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v21, a0, a1, a2);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 1])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60bb183acc81a06d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 1]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 1])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<1, 2>(cat_w(v57, R([vdupq_n_u32(0); 1]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 1]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = iee3670c58a7d5a01(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60f53bf839a0ac44(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: u32;
	let mut v145: u32;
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
								v142 = i0ac1a45e35521c25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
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

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60f7a03eac8ee2a1(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v8 = fla((cx.fp as u64).wrapping_add(512), 64);
	v9 = (!63u32);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a0.wrapping_add(((((623u32 & v9)) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(520), 64);
	{ let i = words1(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla((cx.fp as u64).wrapping_add(524), 64);
	{ let i = words1(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(528), 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla((cx.fp as u64).wrapping_add(532), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64).wrapping_add(532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(536), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla((cx.fp as u64).wrapping_add(540), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla((cx.fp as u64).wrapping_add(544), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla((cx.fp as u64).wrapping_add(548), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64).wrapping_add(548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla((cx.fp as u64).wrapping_add(552), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64).wrapping_add(552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla((cx.fp as u64).wrapping_add(556), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64).wrapping_add(556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(560), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla((cx.fp as u64).wrapping_add(564), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64).wrapping_add(564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla((cx.fp as u64).wrapping_add(568), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64).wrapping_add(568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla((cx.fp as u64).wrapping_add(572), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64).wrapping_add(572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla((cx.fp as u64).wrapping_add(3072), 64);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(512), &v1, 64);
	return ;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i611ab8aca5fda6a1(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i83b9668f775753b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i615fb3120ae5d97d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: u32;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v64 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6175dc28ff3981b6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v27: u8;
	let mut v30: bool;
	let mut v34: u32;
	v0 = k;
	v12 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
	v16 = (((a0.wrapping_add(((v12.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v16)) {
		v19 = 0u32;
		'l3: loop {
			v22 = a2.wrapping_add((((v19 as u64)).wrapping_mul(4u64)));
			v27 = (((a0.wrapping_add(((v12.wrapping_add(8u32).wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
			(((v22 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
			v30 = any(&v0);
			if v30 {
				v34 = v19.wrapping_add(1u32);
				if v30 {
					if ((v34 < v16)) {
						v19 = v34;
						continue 'l3;
					} else {
						return v16;
					}
				} else {
					return v16;
				}
			} else {
				return v16;
			}
		}
	} else {
		return v16;
	}
}

/// `wave_map_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i617f726c1e022a90(cx: Cx) {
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
	i40eb6c9250f81d20(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6188bfb522a46521(cx: Cx) {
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
	i2054dccfe13636f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61b9292c24b590ec(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61d294c2f3fffbf2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61f2d329110599ad(cx: Cx) {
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
	i42b7a30845da384e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61fdb9a4a864ed96(cx: Cx) {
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
	i33f1eb383b0995ab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61ffd20d10c41cd5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i318c6f62114c17c3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i337948620f40b1ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6208024e1bc184f2(cx: Cx) {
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
	ie3a15376182e33c3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

