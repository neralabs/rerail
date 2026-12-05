//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn i945893de95714a31(cx: Cx) {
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
	ib3686865e8a6493a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `blk`, called.
pub(super) unsafe fn i947b070dd375b7ba(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<4>;
	let mut v131: R<4>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<4>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<4>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<4>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<4>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<4>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<4>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<4>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<4>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<4>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<4>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<4>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<4>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<4>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<4>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: R<4>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<4>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v382: R<4>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<4>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v407: R<4>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<4>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v432: R<4>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<4>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<4>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<4>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v482: R<4>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<4>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<4>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<4>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v532: R<4>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<4>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v557: R<4>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<4>;
	let mut v574: u32;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v582: R<4>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<4>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = (((a0 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v91 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, a1);
		v93 = lda_u64(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<2, 4>(shr64(v93, (32u64 as u32) % 64));
		v99 = ceq_r(splat(v95 as u32), v97);
		v100 = and_r(v21, v99);
		v101 = bic_r(v21, v99);
		v102 = any(&v100);
		if v102 {
			v105 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v107 = v52.wrapping_sub(((v105 as u64)));
			v110 = v107;
			break 'b3;
		} else {
			v110 = v29;
			break 'b3;
		}
	}
	'b8: {
		v111 = any(&v101);
		if v111 {
			'b9: {
				v113 = (((v94 as u64)) as *const u32).read_unaligned();
				if ((v113 == 0u32)) {
					v131 = splat64(0u64 as u64);
					break 'b9;
				} else {
					'b12: {
						v123 = v50.wrapping_add(8u64);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v126 = ceq_r(splat(v124 as u32), v97);
						v127 = and_r(v101, v126);
						v128 = bic_r(v101, v126);
						v129 = any(&v127);
						if v129 {
							v135 = (((v50.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v54.wrapping_sub(((v135 as u64)));
							v140 = v137;
							break 'b12;
						} else {
							v140 = v29;
							break 'b12;
						}
					}
					v141 = any(&v128);
					if v141 {
						'b17: {
							v143 = (((v123 as u64)) as *const u32).read_unaligned();
							if ((v143 == 0u32)) {
								v156 = splat64(0u64 as u64);
								break 'b17;
							} else {
								'b20: {
									v148 = v50.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v151 = ceq_r(splat(v149 as u32), v97);
									v152 = and_r(v128, v151);
									v153 = bic_r(v128, v151);
									v154 = any(&v152);
									if v154 {
										v160 = (((v50.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v162 = v56.wrapping_sub(((v160 as u64)));
										v165 = v162;
										break 'b20;
									} else {
										v165 = v29;
										break 'b20;
									}
								}
								v166 = any(&v153);
								if v166 {
									'b25: {
										v168 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v168 == 0u32)) {
											v181 = splat64(0u64 as u64);
											break 'b25;
										} else {
											'b28: {
												v173 = v50.wrapping_add(24u64);
												v174 = (((v173 as u64)) as *const u32).read_unaligned();
												v176 = ceq_r(splat(v174 as u32), v97);
												v177 = and_r(v153, v176);
												v178 = bic_r(v153, v176);
												v179 = any(&v177);
												if v179 {
													v185 = (((v50.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v187 = v58.wrapping_sub(((v185 as u64)));
													v190 = v187;
													break 'b28;
												} else {
													v190 = v29;
													break 'b28;
												}
											}
											v191 = any(&v178);
											if v191 {
												'b33: {
													v193 = (((v173 as u64)) as *const u32).read_unaligned();
													if ((v193 == 0u32)) {
														v206 = splat64(0u64 as u64);
														break 'b33;
													} else {
														'b36: {
															v198 = v50.wrapping_add(32u64);
															v199 = (((v198 as u64)) as *const u32).read_unaligned();
															v201 = ceq_r(splat(v199 as u32), v97);
															v202 = and_r(v178, v201);
															v203 = bic_r(v178, v201);
															v204 = any(&v202);
															if v204 {
																v210 = (((v50.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v212 = v60.wrapping_sub(((v210 as u64)));
																v215 = v212;
																break 'b36;
															} else {
																v215 = v29;
																break 'b36;
															}
														}
														v216 = any(&v203);
														if v216 {
															'b41: {
																v218 = (((v198 as u64)) as *const u32).read_unaligned();
																if ((v218 == 0u32)) {
																	v231 = splat64(0u64 as u64);
																	break 'b41;
																} else {
																	'b44: {
																		v223 = v50.wrapping_add(40u64);
																		v224 = (((v223 as u64)) as *const u32).read_unaligned();
																		v226 = ceq_r(splat(v224 as u32), v97);
																		v227 = and_r(v203, v226);
																		v228 = bic_r(v203, v226);
																		v229 = any(&v227);
																		if v229 {
																			v235 = (((v50.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v237 = v62.wrapping_sub(((v235 as u64)));
																			v240 = v237;
																			break 'b44;
																		} else {
																			v240 = v29;
																			break 'b44;
																		}
																	}
																	v241 = any(&v228);
																	if v241 {
																		'b49: {
																			v243 = (((v223 as u64)) as *const u32).read_unaligned();
																			if ((v243 == 0u32)) {
																				v256 = splat64(0u64 as u64);
																				break 'b49;
																			} else {
																				'b52: {
																					v248 = v50.wrapping_add(48u64);
																					v249 = (((v248 as u64)) as *const u32).read_unaligned();
																					v251 = ceq_r(splat(v249 as u32), v97);
																					v252 = and_r(v228, v251);
																					v253 = bic_r(v228, v251);
																					v254 = any(&v252);
																					if v254 {
																						v260 = (((v50.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																						v262 = v64.wrapping_sub(((v260 as u64)));
																						v265 = v262;
																						break 'b52;
																					} else {
																						v265 = v29;
																						break 'b52;
																					}
																				}
																				v266 = any(&v253);
																				if v266 {
																					'b57: {
																						v268 = (((v248 as u64)) as *const u32).read_unaligned();
																						if ((v268 == 0u32)) {
																							v281 = splat64(0u64 as u64);
																							break 'b57;
																						} else {
																							'b60: {
																								v273 = v50.wrapping_add(56u64);
																								v274 = (((v273 as u64)) as *const u32).read_unaligned();
																								v276 = ceq_r(splat(v274 as u32), v97);
																								v277 = and_r(v253, v276);
																								v278 = bic_r(v253, v276);
																								v279 = any(&v277);
																								if v279 {
																									v285 = (((v50.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																									v287 = v66.wrapping_sub(((v285 as u64)));
																									v290 = v287;
																									break 'b60;
																								} else {
																									v290 = v29;
																									break 'b60;
																								}
																							}
																							v291 = any(&v278);
																							if v291 {
																								'b65: {
																									v293 = (((v273 as u64)) as *const u32).read_unaligned();
																									if ((v293 == 0u32)) {
																										v306 = splat64(0u64 as u64);
																										break 'b65;
																									} else {
																										'b68: {
																											v298 = v50.wrapping_add(64u64);
																											v299 = (((v298 as u64)) as *const u32).read_unaligned();
																											v301 = ceq_r(splat(v299 as u32), v97);
																											v302 = and_r(v278, v301);
																											v303 = bic_r(v278, v301);
																											v304 = any(&v302);
																											if v304 {
																												v310 = (((v50.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																												v312 = v68.wrapping_sub(((v310 as u64)));
																												v315 = v312;
																												break 'b68;
																											} else {
																												v315 = v29;
																												break 'b68;
																											}
																										}
																										v316 = any(&v303);
																										if v316 {
																											'b73: {
																												v318 = (((v298 as u64)) as *const u32).read_unaligned();
																												if ((v318 == 0u32)) {
																													v331 = splat64(0u64 as u64);
																													break 'b73;
																												} else {
																													'b76: {
																														v323 = v50.wrapping_add(72u64);
																														v324 = (((v323 as u64)) as *const u32).read_unaligned();
																														v326 = ceq_r(splat(v324 as u32), v97);
																														v327 = and_r(v303, v326);
																														v328 = bic_r(v303, v326);
																														v329 = any(&v327);
																														if v329 {
																															v335 = (((v50.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																															v337 = v70.wrapping_sub(((v335 as u64)));
																															v340 = v337;
																															break 'b76;
																														} else {
																															v340 = v29;
																															break 'b76;
																														}
																													}
																													v341 = any(&v328);
																													if v341 {
																														'b81: {
																															v343 = (((v323 as u64)) as *const u32).read_unaligned();
																															if ((v343 == 0u32)) {
																																v356 = splat64(0u64 as u64);
																																break 'b81;
																															} else {
																																'b84: {
																																	v348 = v50.wrapping_add(80u64);
																																	v349 = (((v348 as u64)) as *const u32).read_unaligned();
																																	v351 = ceq_r(splat(v349 as u32), v97);
																																	v352 = and_r(v328, v351);
																																	v353 = bic_r(v328, v351);
																																	v354 = any(&v352);
																																	if v354 {
																																		v360 = (((v50.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																																		v362 = v72.wrapping_sub(((v360 as u64)));
																																		v365 = v362;
																																		break 'b84;
																																	} else {
																																		v365 = v29;
																																		break 'b84;
																																	}
																																}
																																v366 = any(&v353);
																																if v366 {
																																	'b89: {
																																		v368 = (((v348 as u64)) as *const u32).read_unaligned();
																																		if ((v368 == 0u32)) {
																																			v381 = splat64(0u64 as u64);
																																			break 'b89;
																																		} else {
																																			'b92: {
																																				v373 = v50.wrapping_add(88u64);
																																				v374 = (((v373 as u64)) as *const u32).read_unaligned();
																																				v376 = ceq_r(splat(v374 as u32), v97);
																																				v377 = and_r(v353, v376);
																																				v378 = bic_r(v353, v376);
																																				v379 = any(&v377);
																																				if v379 {
																																					v385 = (((v50.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																																					v387 = v74.wrapping_sub(((v385 as u64)));
																																					v390 = v387;
																																					break 'b92;
																																				} else {
																																					v390 = v29;
																																					break 'b92;
																																				}
																																			}
																																			v391 = any(&v378);
																																			if v391 {
																																				'b97: {
																																					v393 = (((v373 as u64)) as *const u32).read_unaligned();
																																					if ((v393 == 0u32)) {
																																						v406 = splat64(0u64 as u64);
																																						break 'b97;
																																					} else {
																																						'b100: {
																																							v398 = v50.wrapping_add(96u64);
																																							v399 = (((v398 as u64)) as *const u32).read_unaligned();
																																							v401 = ceq_r(splat(v399 as u32), v97);
																																							v402 = and_r(v378, v401);
																																							v403 = bic_r(v378, v401);
																																							v404 = any(&v402);
																																							if v404 {
																																								v410 = (((v50.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																																								v412 = v76.wrapping_sub(((v410 as u64)));
																																								v415 = v412;
																																								break 'b100;
																																							} else {
																																								v415 = v29;
																																								break 'b100;
																																							}
																																						}
																																						v416 = any(&v403);
																																						if v416 {
																																							'b105: {
																																								v418 = (((v398 as u64)) as *const u32).read_unaligned();
																																								if ((v418 == 0u32)) {
																																									v431 = splat64(0u64 as u64);
																																									break 'b105;
																																								} else {
																																									'b108: {
																																										v423 = v50.wrapping_add(104u64);
																																										v424 = (((v423 as u64)) as *const u32).read_unaligned();
																																										v426 = ceq_r(splat(v424 as u32), v97);
																																										v427 = and_r(v403, v426);
																																										v428 = bic_r(v403, v426);
																																										v429 = any(&v427);
																																										if v429 {
																																											v435 = (((v50.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																											v437 = v78.wrapping_sub(((v435 as u64)));
																																											v440 = v437;
																																											break 'b108;
																																										} else {
																																											v440 = v29;
																																											break 'b108;
																																										}
																																									}
																																									v441 = any(&v428);
																																									if v441 {
																																										'b113: {
																																											v443 = (((v423 as u64)) as *const u32).read_unaligned();
																																											if ((v443 == 0u32)) {
																																												v456 = splat64(0u64 as u64);
																																												break 'b113;
																																											} else {
																																												'b116: {
																																													v448 = v50.wrapping_add(112u64);
																																													v449 = (((v448 as u64)) as *const u32).read_unaligned();
																																													v451 = ceq_r(splat(v449 as u32), v97);
																																													v452 = and_r(v428, v451);
																																													v453 = bic_r(v428, v451);
																																													v454 = any(&v452);
																																													if v454 {
																																														v460 = (((v50.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																														v462 = v80.wrapping_sub(((v460 as u64)));
																																														v465 = v462;
																																														break 'b116;
																																													} else {
																																														v465 = v29;
																																														break 'b116;
																																													}
																																												}
																																												v466 = any(&v453);
																																												if v466 {
																																													'b121: {
																																														v468 = (((v448 as u64)) as *const u32).read_unaligned();
																																														if ((v468 == 0u32)) {
																																															v481 = splat64(0u64 as u64);
																																															break 'b121;
																																														} else {
																																															'b124: {
																																																v473 = v50.wrapping_add(120u64);
																																																v474 = (((v473 as u64)) as *const u32).read_unaligned();
																																																v476 = ceq_r(splat(v474 as u32), v97);
																																																v477 = and_r(v453, v476);
																																																v478 = bic_r(v453, v476);
																																																v479 = any(&v477);
																																																if v479 {
																																																	v485 = (((v50.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																																	v487 = v82.wrapping_sub(((v485 as u64)));
																																																	v490 = v487;
																																																	break 'b124;
																																																} else {
																																																	v490 = v29;
																																																	break 'b124;
																																																}
																																															}
																																															v491 = any(&v478);
																																															if v491 {
																																																'b129: {
																																																	v493 = (((v473 as u64)) as *const u32).read_unaligned();
																																																	if ((v493 == 0u32)) {
																																																		v506 = splat64(0u64 as u64);
																																																		break 'b129;
																																																	} else {
																																																		'b132: {
																																																			v498 = v50.wrapping_add(128u64);
																																																			v499 = (((v498 as u64)) as *const u32).read_unaligned();
																																																			v501 = ceq_r(splat(v499 as u32), v97);
																																																			v502 = and_r(v478, v501);
																																																			v503 = bic_r(v478, v501);
																																																			v504 = any(&v502);
																																																			if v504 {
																																																				v510 = (((v50.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																																				v512 = v84.wrapping_sub(((v510 as u64)));
																																																				v515 = v512;
																																																				break 'b132;
																																																			} else {
																																																				v515 = v29;
																																																				break 'b132;
																																																			}
																																																		}
																																																		v516 = any(&v503);
																																																		if v516 {
																																																			'b137: {
																																																				v518 = (((v498 as u64)) as *const u32).read_unaligned();
																																																				if ((v518 == 0u32)) {
																																																					v531 = splat64(0u64 as u64);
																																																					break 'b137;
																																																				} else {
																																																					'b140: {
																																																						v523 = v50.wrapping_add(136u64);
																																																						v524 = (((v523 as u64)) as *const u32).read_unaligned();
																																																						v526 = ceq_r(splat(v524 as u32), v97);
																																																						v527 = and_r(v503, v526);
																																																						v528 = bic_r(v503, v526);
																																																						v529 = any(&v527);
																																																						if v529 {
																																																							v535 = (((v50.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																																							v537 = v86.wrapping_sub(((v535 as u64)));
																																																							v540 = v537;
																																																							break 'b140;
																																																						} else {
																																																							v540 = v29;
																																																							break 'b140;
																																																						}
																																																					}
																																																					v541 = any(&v528);
																																																					if v541 {
																																																						'b145: {
																																																							v543 = (((v523 as u64)) as *const u32).read_unaligned();
																																																							if ((v543 == 0u32)) {
																																																								v556 = splat64(0u64 as u64);
																																																								break 'b145;
																																																							} else {
																																																								'b148: {
																																																									v548 = v50.wrapping_add(144u64);
																																																									v549 = (((v548 as u64)) as *const u32).read_unaligned();
																																																									v551 = ceq_r(splat(v549 as u32), v97);
																																																									v552 = and_r(v528, v551);
																																																									v553 = bic_r(v528, v551);
																																																									v554 = any(&v552);
																																																									if v554 {
																																																										v560 = (((v50.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																																										v562 = v88.wrapping_sub(((v560 as u64)));
																																																										v565 = v562;
																																																										break 'b148;
																																																									} else {
																																																										v565 = v29;
																																																										break 'b148;
																																																									}
																																																								}
																																																								v566 = any(&v553);
																																																								if v566 {
																																																									'b153: {
																																																										v568 = (((v548 as u64)) as *const u32).read_unaligned();
																																																										if ((v568 == 0u32)) {
																																																											v581 = splat64(0u64 as u64);
																																																											break 'b153;
																																																										} else {
																																																											'b156: {
																																																												v574 = (((v50.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																																												v576 = ceq_r(splat(v574 as u32), v97);
																																																												v577 = and_r(v553, v576);
																																																												v578 = bic_r(v553, v576);
																																																												v579 = any(&v577);
																																																												if v579 {
																																																													v585 = (((v50.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																																													v587 = v90.wrapping_sub(((v585 as u64)));
																																																													v590 = v587;
																																																													break 'b156;
																																																												} else {
																																																													v590 = v29;
																																																													break 'b156;
																																																												}
																																																											}
																																																											v591 = any(&v578);
																																																											if v591 {
																																																												v593 = bsl_w(v578, splat64(0u64 as u64), splat64(v590 as u64));
																																																												v581 = v593;
																																																												break 'b153;
																																																											} else {
																																																												v581 = splat64(v590 as u64);
																																																												break 'b153;
																																																											}
																																																										}
																																																									}
																																																									v582 = bsl_w(v553, v581, splat64(v565 as u64));
																																																									v556 = v582;
																																																									break 'b145;
																																																								} else {
																																																									v556 = splat64(v565 as u64);
																																																									break 'b145;
																																																								}
																																																							}
																																																						}
																																																						v557 = bsl_w(v528, v556, splat64(v540 as u64));
																																																						v531 = v557;
																																																						break 'b137;
																																																					} else {
																																																						v531 = splat64(v540 as u64);
																																																						break 'b137;
																																																					}
																																																				}
																																																			}
																																																			v532 = bsl_w(v503, v531, splat64(v515 as u64));
																																																			v506 = v532;
																																																			break 'b129;
																																																		} else {
																																																			v506 = splat64(v515 as u64);
																																																			break 'b129;
																																																		}
																																																	}
																																																}
																																																v507 = bsl_w(v478, v506, splat64(v490 as u64));
																																																v481 = v507;
																																																break 'b121;
																																															} else {
																																																v481 = splat64(v490 as u64);
																																																break 'b121;
																																															}
																																														}
																																													}
																																													v482 = bsl_w(v453, v481, splat64(v465 as u64));
																																													v456 = v482;
																																													break 'b113;
																																												} else {
																																													v456 = splat64(v465 as u64);
																																													break 'b113;
																																												}
																																											}
																																										}
																																										v457 = bsl_w(v428, v456, splat64(v440 as u64));
																																										v431 = v457;
																																										break 'b105;
																																									} else {
																																										v431 = splat64(v440 as u64);
																																										break 'b105;
																																									}
																																								}
																																							}
																																							v432 = bsl_w(v403, v431, splat64(v415 as u64));
																																							v406 = v432;
																																							break 'b97;
																																						} else {
																																							v406 = splat64(v415 as u64);
																																							break 'b97;
																																						}
																																					}
																																				}
																																				v407 = bsl_w(v378, v406, splat64(v390 as u64));
																																				v381 = v407;
																																				break 'b89;
																																			} else {
																																				v381 = splat64(v390 as u64);
																																				break 'b89;
																																			}
																																		}
																																	}
																																	v382 = bsl_w(v353, v381, splat64(v365 as u64));
																																	v356 = v382;
																																	break 'b81;
																																} else {
																																	v356 = splat64(v365 as u64);
																																	break 'b81;
																																}
																															}
																														}
																														v357 = bsl_w(v328, v356, splat64(v340 as u64));
																														v331 = v357;
																														break 'b73;
																													} else {
																														v331 = splat64(v340 as u64);
																														break 'b73;
																													}
																												}
																											}
																											v332 = bsl_w(v303, v331, splat64(v315 as u64));
																											v306 = v332;
																											break 'b65;
																										} else {
																											v306 = splat64(v315 as u64);
																											break 'b65;
																										}
																									}
																								}
																								v307 = bsl_w(v278, v306, splat64(v290 as u64));
																								v281 = v307;
																								break 'b57;
																							} else {
																								v281 = splat64(v290 as u64);
																								break 'b57;
																							}
																						}
																					}
																					v282 = bsl_w(v253, v281, splat64(v265 as u64));
																					v256 = v282;
																					break 'b49;
																				} else {
																					v256 = splat64(v265 as u64);
																					break 'b49;
																				}
																			}
																		}
																		v257 = bsl_w(v228, v256, splat64(v240 as u64));
																		v231 = v257;
																		break 'b41;
																	} else {
																		v231 = splat64(v240 as u64);
																		break 'b41;
																	}
																}
															}
															v232 = bsl_w(v203, v231, splat64(v215 as u64));
															v206 = v232;
															break 'b33;
														} else {
															v206 = splat64(v215 as u64);
															break 'b33;
														}
													}
												}
												v207 = bsl_w(v178, v206, splat64(v190 as u64));
												v181 = v207;
												break 'b25;
											} else {
												v181 = splat64(v190 as u64);
												break 'b25;
											}
										}
									}
									v182 = bsl_w(v153, v181, splat64(v165 as u64));
									v156 = v182;
									break 'b17;
								} else {
									v156 = splat64(v165 as u64);
									break 'b17;
								}
							}
						}
						v157 = bsl_w(v128, v156, splat64(v140 as u64));
						v131 = v157;
						break 'b9;
					} else {
						v131 = splat64(v140 as u64);
						break 'b9;
					}
				}
			}
			v132 = bsl_w(v101, v131, splat64(v110 as u64));
			v117 = v132;
			break 'b8;
		} else {
			v117 = splat64(v110 as u64);
			break 'b8;
		}
	}
	return add64(v117, cat_w((lo::<2, 4>(v93)), R([vdupq_n_u32(0); 2])));
}

/// `runs_row_digest`, called.
pub(super) unsafe fn i948aacc1f5080aba(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: R<4>;
	let mut v14: u32;
	let mut v20: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: bool;
	let mut v21: R<4>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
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
	v21 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `atoms_find`, called.
pub(super) unsafe fn i94b13f1dc8ea8351(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v8, v17);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v50, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = i50bedd98264cc51b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v50, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v50, v51);
								break 'b4;
							}
						} else {
							(v68, v69) = (v50, v51);
							break 'b4;
						}
					} else {
						(v68, v69) = (v50, v51);
						break 'b4;
					}
				} else {
					(v68, v69) = (v50, v51);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v87 = (v49.wrapping_add(1u32) & v33);
			if v71 {
				(v49, v50, v51) = (v87, v68, v69);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `seq_b`, called.
pub(super) unsafe fn i94baae38fb9203f7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u64;
	'b3: {
		v0 = k;
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		if ((a2 == 0u32)) {
			v40 = 3u32;
			break 'b3;
		} else {
			v40 = 4u32;
			break 'b3;
		}
	}
	v51 = (((v25.wrapping_add(((v29.wrapping_add(v27.wrapping_add(a1).wrapping_mul(v31).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v52 = v51.wrapping_add(a2);
	v58 = v33.wrapping_add(2u32.wrapping_mul(a1).wrapping_add(a2).wrapping_mul(v35).wrapping_add(0u32).wrapping_mul(64u32));
	v59 = (cx.fp as u64).wrapping_add(5120);
	(((v59.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v40);
	(((v59.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v59.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v59.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v52);
	(((v59.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v58);
	(((v59.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(64u32);
	return ;
}

/// `rl_find`, called.
pub(super) unsafe fn i94f392ebb2d5cdb1(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `named_blocks_named_blocks_items_inner`, called.
pub(super) unsafe fn i94f61a8a5a70dd66(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `kill_place`, called.
pub(super) unsafe fn i9511a29125609cf8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v20 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v71);
											v82 = id16549d8497e49db(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, a4);
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i951695fbf460dc20(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `sk_add`, called.
pub(super) unsafe fn i952828f3c5d016ad(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: R<2>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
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
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v246: u32;
	let mut v256: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v169: u32;
	let mut v273: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v309: R<2>;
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
		v38 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<2, 4>(shr64(v40, (56u64 as u32) % 64));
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
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 2])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words2(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = ld_u32((0u64.wrapping_add((v83 as u64))) as *const u8, ix_on(v11, v90), 4);
					{ let i = words2(v90); stj_u32(v11, add_r(v95, splat(v94 as u32)), |j| ((0u64.wrapping_add((v83 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			i82e25813cbc6c902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = i6ad758dfc7c9f730(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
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
												ifc8785e48fa36c0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, v163, ((v164 as u64)));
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
						i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = i5aa7d5763d849935(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v111, v180, v179);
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
					v203 = i9a29af91e538d2d5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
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
								i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0);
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
														i3a6b406ea5d10aa7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v275, a0, v281.wrapping_add(((v255 as i64))), v261);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v287 = any(&v276);
												if v287 {
													v290 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													ifc8785e48fa36c0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v276, a0, v290.wrapping_add(((v255 as i64))), v261);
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
									v309 = i6ad758dfc7c9f730(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v304, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v312 = any(&v305);
							if v312 {
								'b109: {
									i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v305, a0, a1, a2);
									v315 = (a0 as i64);
									if v312 {
										v318 = 0u32;
										'l108: loop {
											v319 = (v315 as u64);
											v320 = v319.wrapping_add(80u64);
											v322 = v320.wrapping_add(((v318 as u64)));
											v323 = i5aa7d5763d849935(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v305, v319, v318);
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
						v342 = ib2ea1529f7f9fccf(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, v100);
						v344 = ceq_r(v342, R([vdupq_n_u32(0); 2]));
						v345 = and_r(v11, v344);
						v346 = any(&v345);
						if v346 {
							ib21a436a4ae3b078(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v345, a0, a1, a2);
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

/// `enc_word`, called.
pub(super) unsafe fn i953675da1a866d6d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v111: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v220: bool;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v140: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v222: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v180: R<2>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v245: R<4>;
	let mut v300: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v264: R<4>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v312: bool;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v276: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v691: R<4>;
	let mut v693: R<2>;
	let mut v695: R<4>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v701: R<4>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: bool;
	let mut v708: R<2>;
	let mut v709: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v334: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v314: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v500: R<4>;
	let mut v502: R<4>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v511: R<4>;
	let mut v714: R<4>;
	let mut v715: R<4>;
	let mut v717: R<2>;
	let mut v718: R<4>;
	let mut v720: R<4>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v726: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<4>;
	let mut v729: R<2>;
	let mut v730: R<4>;
	let mut v731: R<4>;
	let mut v710: R<2>;
	let mut v711: R<4>;
	let mut v348: bool;
	let mut v533: bool;
	let mut v512: R<4>;
	let mut v518: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v738: bool;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v350: R<4>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v740: R<4>;
	let mut v791: R<4>;
	let mut v792: R<4>;
	let mut v794: R<2>;
	let mut v795: R<4>;
	let mut v797: R<4>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v542: R<4>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v551: R<4>;
	let mut v552: R<4>;
	let mut v554: R<4>;
	let mut v556: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v569: R<4>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v592: R<4>;
	let mut v593: R<4>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v752: R<4>;
	let mut v756: R<4>;
	let mut v757: R<4>;
	let mut v759: R<4>;
	let mut v761: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v774: R<4>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v741: R<2>;
	let mut v742: R<4>;
	let mut v743: R<2>;
	let mut v809: bool;
	let mut v382: R<4>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<4>;
	let mut v582: R<2>;
	let mut v599: R<2>;
	let mut v601: R<4>;
	let mut v602: R<4>;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v787: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v811: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v614: bool;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v812: R<4>;
	let mut v813: R<2>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v486: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v616: R<4>;
	let mut v828: bool;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v635: R<4>;
	let mut v636: R<4>;
	let mut v639: R<4>;
	let mut v641: R<4>;
	let mut v642: R<4>;
	let mut v644: R<2>;
	let mut v648: R<4>;
	let mut v649: R<4>;
	let mut v651: R<4>;
	let mut v654: R<4>;
	let mut v655: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v668: R<4>;
	let mut v676: R<4>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v442: bool;
	let mut v681: R<2>;
	let mut v866: R<2>;
	let mut v870: R<4>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v830: R<2>;
	let mut v832: R<4>;
	let mut v833: R<4>;
	let mut v835: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v848: R<4>;
	let mut v856: R<4>;
	let mut v857: bool;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v882: R<2>;
	let mut v451: R<4>;
	let mut v453: R<4>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v470: R<4>;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v45 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v49 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v53 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v57 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v61 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v65 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v69 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 2]));
				v94 = lo::<2, 4>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 2])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<2, 4>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = i97e36c521e96a079(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v133 = mul64(v130, cat_w((lo::<2, 4>(v65)), R([vdupq_n_u32(0); 2])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v140 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v145 = sub64(v124, add64(v140, shr64(v133, (16u64 as u32) % 64)));
										v148 = bsl_w(v126, sub64(v145, v69), v124);
										v151 = v148;
										break 'b25;
									} else {
										v151 = v124;
										break 'b25;
									}
								}
								v153 = mul64(cat_w(v107, R([vdupq_n_u32(0); 2])), v92);
								v155 = ge64(v153, add64(v91, splat64(64u64 as u64)));
								v159 = orr_r(v155, ge64(v91, add64(v153, v92)));
								v160 = and_r(v117, v159);
								v161 = bic_r(v117, v160);
								v163 = ge64(v153, v91);
								v164 = bic_r(v161, v163);
								v168 = shlv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v153, v91))), R([vdupq_n_u32(0); 2]))), splat(63)));
								v176 = bsl_w(v117, orr_r(v108, bsl_w(v161, bsl_w(v164, shrv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v91, v153))), R([vdupq_n_u32(0); 2]))), splat(63))), v168), splat64(0u64 as u64))), v108);
								v177 = bic_r(v117, v79);
								v178 = any(&v177);
								if v178 {
									v180 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v177, v180, v176);
									continue 'l6;
								} else {
									v111 = v176;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v184 = ceq_r(v41, splat(2u32 as u32));
				v185 = and_r(v87, v184);
				v186 = any(&v185);
				if v186 {
					v192 = ceq_r(a4, splat(0u32 as u32));
					v193 = bic_r(v185, v192);
					v194 = bsl_r(v193, v53, v45);
					v196 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v197 = cat_w(v194, R([vdupq_n_u32(0); 2]));
					v199 = lo::<2, 4>(bsl_w(v185, { let w0 = l64(v196); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v200 = add64(v196, splat64(63u64 as u64));
					v202 = add64(bsl_w(v185, { let w0 = l64(v200); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v205 = lt64(v202, cat_w(v57, R([vdupq_n_u32(0); 2])));
					v206 = bic_r(v185, v205);
					v208 = bsl_r(v206, v57, (lo::<2, 4>(v202)));
					(v217, v218, v219) = (v185, v199, v85);
					'l17: loop {
						'b28: {
							v220 = any(&v217);
							if v220 {
								v228 = clt_r(v218, v208);
								v229 = and_r(v217, v228);
								v230 = any(&v229);
								if v230 {
									'b38: {
										v233 = ib45913579931e868(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v229, a0, a3, v218);
										v234 = and_r(v229, v192);
										v235 = bic_r(v229, v192);
										v236 = any(&v234);
										if v236 {
											v239 = i97e36c521e96a079(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v234, a0, a3, v233);
											v240 = v239;
											v242 = sub64(v240, v61);
											v245 = v242;
											break 'b38;
										} else {
											v245 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v247 = bsl_w(v235, cat_w(v233, R([vdupq_n_u32(0); 2])), v245);
									v249 = mul64(cat_w(v218, R([vdupq_n_u32(0); 2])), v197);
									v251 = ge64(v249, add64(v196, splat64(64u64 as u64)));
									v255 = orr_r(v251, ge64(v196, add64(v249, v197)));
									v256 = and_r(v229, v255);
									v257 = bic_r(v229, v256);
									v259 = ge64(v249, v196);
									v260 = bic_r(v257, v259);
									v264 = shlv64(v247, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v249, v196))), R([vdupq_n_u32(0); 2]))), splat(63)));
									v272 = bsl_w(v229, orr_r(v219, bsl_w(v257, bsl_w(v260, shrv64(v247, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v196, v249))), R([vdupq_n_u32(0); 2]))), splat(63))), v264), splat64(0u64 as u64))), v219);
									v273 = bic_r(v229, v84);
									v274 = any(&v273);
									if v274 {
										v276 = add_r(v218, splat(1u32 as u32));
										(v217, v218, v219) = (v273, v276, v272);
										continue 'l17;
									} else {
										v222 = v272;
										break 'b28;
									}
								} else {
									v222 = v219;
									break 'b28;
								}
							} else {
								v222 = v219;
								break 'b28;
							}
						}
						v223 = bic_r(v185, v84);
						v224 = bsl_w(v223, v222, v86);
						v225 = orr_r(v84, v223);
						(v211, v212, v213) = (v225, v222, v224);
						break 'b18;
					}
				} else {
					(v211, v212, v213) = (v84, v85, v86);
					break 'b18;
				}
			}
			v214 = bic_r(v87, v211);
			v215 = any(&v214);
			if v215 {
				'b37: {
					v280 = ceq_r(v41, splat(4u32 as u32));
					v281 = and_r(v214, v280);
					v282 = any(&v281);
					if v282 {
						'b40: {
							v286 = lda_u64(add64(a0, splat64(248u64 as u64)), v281);
							v288 = ceq_r(a4, splat(0u32 as u32));
							v289 = and_r(v281, v288);
							v290 = any(&v289);
							if v290 {
								v300 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v309, v310, v311) = (v289, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v312 = any(&v309);
										if v312 {
											v318 = cgt_r(sub_r(v310, v311), splat(1u32 as u32));
											v319 = and_r(v309, v318);
											v320 = any(&v319);
											if v320 {
												v324 = R(core::array::from_fn(|r| vshlq_u32(add_r(v311, v310).0[r], vdupq_n_s32(-1))));
												v326 = lda_u32(add64(a3, splat64(24u64 as u64)), v319);
												v328 = lda_u32(add64(a3, splat64(28u64 as u64)), v319);
												v334 = lda_u64(add64(v286, cat_w(add_r(add_r(v326, mul_r(v324, v328)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v319);
												v336 = ge64(v300, v334);
												v337 = and_r(v319, v336);
												v338 = bic_r(v319, v336);
												v339 = bsl_r(v337, v324, v311);
												v340 = bsl_r(v338, v324, v310);
												v341 = bic_r(v319, v211);
												(v309, v310, v311) = (v341, v340, v339);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v314 = bic_r(v289, v211);
									(v344, v345, v346, v347) = (v314, v311, v24, v212);
									'l59: loop {
										'b76: {
											v348 = any(&v344);
											if v348 {
												v355 = clt_r(v345, v57);
												v356 = and_r(v344, v355);
												v357 = any(&v356);
												if v357 {
													'b96: {
														v361 = lda_u32(add64(a3, splat64(24u64 as u64)), v356);
														v363 = lda_u32(add64(a3, splat64(28u64 as u64)), v356);
														v365 = add_r(v361, mul_r(v345, v363));
														v369 = lda_u64(add64(v286, cat_w(add_r(v365, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v356);
														v370 = add64(v300, splat64(64u64 as u64));
														v372 = ge64(v369, v370);
														v373 = and_r(v356, v372);
														v374 = orr_r(v346, v373);
														v375 = bic_r(v356, v374);
														v376 = bic_r(v375, v211);
														v377 = any(&v376);
														if v377 {
															v382 = lda_u64(add64(v286, cat_w(v365, R([vdupq_n_u32(0); 2]))), v376);
															v386 = lda_u64(add64(v286, cat_w(add_r(v365, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v376);
															v387 = v386;
															v388 = v382;
															v389 = sub64(v387, v388);
															v390 = { let w0 = l64(v389); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v392 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v390)));
															v393 = mul_r(v345, splat(128u32 as u32));
															v394 = sub_r(v49, v393);
															v396 = clt_r(splat(128u32 as u32), v394);
															v397 = bic_r(v376, v396);
															v398 = bsl_r(v397, v394, splat(128u32 as u32));
															v400 = ceq_r(v392, splat(0u32 as u32));
															v401 = and_r(v376, v400);
															v402 = bic_r(v376, v374);
															v403 = bic_r(v402, v401);
															v404 = bic_r(v403, v211);
															v405 = any(&v404);
															if v405 {
																'b108: {
																	v411 = ge64(v369, v300);
																	v412 = bic_r(v404, v411);
																	v413 = any(&v412);
																	if v413 {
																		v416 = sub64(v300, v369);
																		v417 = cat_w(v392, R([vdupq_n_u32(0); 2]));
																		v420 = bsl_r(v412, (lo::<2, 4>(bsl_w(v412, { let w0 = l64(v416); let w1 = l64(v417); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(0u32 as u32));
																		v423 = v420;
																		break 'b108;
																	} else {
																		v423 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v424 = add64(v300, splat64(63u64 as u64));
																v425 = sub64(v424, v369);
																v426 = cat_w(v392, R([vdupq_n_u32(0); 2]));
																v429 = add_r((lo::<2, 4>(bsl_w(v404, { let w0 = l64(v425); let w1 = l64(v426); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v431 = clt_r(v398, v429);
																v432 = bic_r(v404, v431);
																v433 = bsl_r(v432, v429, v398);
																v435 = lt64(v424, v369);
																v436 = and_r(v404, v435);
																v437 = bsl_r(v436, splat(0u32 as u32), v433);
																(v439, v440, v441) = (v404, v423, v347);
																'l114: loop {
																	v442 = any(&v439);
																	if v442 {
																		v445 = clt_r(v440, v437);
																		v446 = and_r(v439, v445);
																		v447 = any(&v446);
																		if v447 {
																			v451 = i97e36c521e96a079(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v446, a0, a3, add_r(v393, v440));
																			v453 = sub64(v451, v388);
																			v456 = add64(v369, mul64(cat_w(v440, R([vdupq_n_u32(0); 2])), v426));
																			v457 = ge64(v456, v370);
																			v461 = orr_r(v457, ge64(v300, add64(v456, v426)));
																			v462 = and_r(v446, v461);
																			v463 = bic_r(v446, v462);
																			v465 = ge64(v456, v300);
																			v466 = bic_r(v463, v465);
																			v470 = shlv64(v453, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v456, v300))), R([vdupq_n_u32(0); 2]))), splat(63)));
																			v478 = bsl_w(v446, orr_r(v441, bsl_w(v463, bsl_w(v466, shrv64(v453, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v300, v456))), R([vdupq_n_u32(0); 2]))), splat(63))), v470), splat64(0u64 as u64))), v441);
																			v479 = bic_r(v446, v211);
																			v480 = any(&v479);
																			if v480 {
																				v483 = add_r(v440, splat(1u32 as u32));
																				(v439, v440, v441) = (v479, v483, v478);
																				continue 'l114;
																			} else {
																				v408 = v478;
																				break 'b96;
																			}
																		} else {
																			v408 = v441;
																			break 'b96;
																		}
																	} else {
																		v408 = v441;
																		break 'b96;
																	}
																}
															} else {
																v408 = v347;
																break 'b96;
															}
														} else {
															v408 = v347;
															break 'b96;
														}
													}
													if v377 {
														v486 = add_r(v345, splat(1u32 as u32));
														(v344, v345, v346, v347) = (v376, v486, v374, v408);
														continue 'l59;
													} else {
														v350 = v408;
														break 'b76;
													}
												} else {
													v350 = v347;
													break 'b76;
												}
											} else {
												v350 = v347;
												break 'b76;
											}
										}
										v351 = bsl_w(v314, v350, v213);
										v352 = orr_r(v211, v314);
										(v303, v304, v305) = (v352, v350, v351);
										break 'b40;
									}
								}
							} else {
								(v303, v304, v305) = (v211, v212, v213);
								break 'b40;
							}
						}
						v306 = bic_r(v281, v303);
						v307 = any(&v306);
						if v307 {
							'b61: {
								v490 = cgt_r(v45, splat(0u32 as u32));
								v491 = and_r(v306, v490);
								v492 = any(&v491);
								if v492 {
									v496 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v497 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v499 = lo::<2, 4>(bsl_w(v491, { let w0 = l64(v496); let w1 = l64(v497); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v500 = add64(v496, splat64(63u64 as u64));
									v502 = add64(bsl_w(v491, { let w0 = l64(v500); let w1 = l64(v497); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v505 = lt64(v502, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v506 = bic_r(v491, v505);
									v508 = bsl_r(v506, v57, (lo::<2, 4>(v502)));
									(v530, v531, v532) = (v491, v499, v304);
									'l60: loop {
										v533 = any(&v530);
										if v533 {
											v536 = clt_r(v531, v508);
											v537 = and_r(v530, v536);
											v538 = any(&v537);
											if v538 {
												v542 = mul64(cat_w(v531, R([vdupq_n_u32(0); 2])), v497);
												v544 = lda_u32(add64(a3, splat64(24u64 as u64)), v537);
												v546 = lda_u32(add64(a3, splat64(28u64 as u64)), v537);
												v551 = lda_u64(add64(v286, cat_w(add_r(v544, mul_r(v531, v546)), R([vdupq_n_u32(0); 2]))), v537);
												v552 = v551;
												v554 = sub64(v552, v61);
												v556 = ge64(v542, add64(v496, splat64(64u64 as u64)));
												v560 = orr_r(v556, ge64(v496, add64(v542, v497)));
												v561 = and_r(v537, v560);
												v562 = bic_r(v537, v561);
												v564 = ge64(v542, v496);
												v565 = bic_r(v562, v564);
												v569 = shlv64(v554, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v542, v496))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v577 = bsl_w(v537, orr_r(v532, bsl_w(v562, bsl_w(v565, shrv64(v554, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v496, v542))), R([vdupq_n_u32(0); 2]))), splat(63))), v569), splat64(0u64 as u64))), v532);
												v578 = bic_r(v537, v303);
												v579 = any(&v578);
												if v579 {
													v582 = add_r(v531, splat(1u32 as u32));
													(v530, v531, v532) = (v578, v582, v577);
													continue 'l60;
												} else {
													v511 = v577;
													break 'b61;
												}
											} else {
												v511 = v532;
												break 'b61;
											}
										} else {
											v511 = v532;
											break 'b61;
										}
									}
								} else {
									v511 = v304;
									break 'b61;
								}
							}
							v512 = cat_w(v57, R([vdupq_n_u32(0); 2]));
							v518 = mul64(add64(shr64(add64(mul64(v512, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v520 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v521 = add64(v520, splat64(64u64 as u64));
							v523 = ge64(v518, v521);
							v524 = and_r(v306, v523);
							v525 = bsl_w(v524, v511, v305);
							v526 = orr_r(v303, v524);
							v527 = bic_r(v306, v526);
							v528 = any(&v527);
							if v528 {
								'b89: {
									v586 = lt64(v518, v520);
									v587 = and_r(v527, v586);
									v588 = bic_r(v527, v586);
									v589 = any(&v587);
									if v589 {
										v592 = sub64(v520, v518);
										v593 = cat_w(v53, R([vdupq_n_u32(0); 2]));
										v595 = lo::<2, 4>(bsl_w(v587, { let w0 = l64(v592); let w1 = l64(v593); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v598 = v595;
										break 'b89;
									} else {
										v598 = splat(v28 as u32);
										break 'b89;
									}
								}
								v599 = bsl_r(v588, splat(0u32 as u32), v598);
								v601 = sub64(add64(v520, splat64(63u64 as u64)), v518);
								v602 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v605 = add_r((lo::<2, 4>(bsl_w(v527, { let w0 = l64(v601); let w1 = l64(v602); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v607 = clt_r(v57, v605);
								v608 = bic_r(v527, v607);
								v609 = bsl_r(v608, v605, v57);
								(v611, v612, v613) = (v527, v599, v511);
								'l97: loop {
									'b111: {
										v614 = any(&v611);
										if v614 {
											v621 = clt_r(v612, v609);
											v622 = and_r(v611, v621);
											v623 = any(&v622);
											if v623 {
												v627 = lda_u32(add64(a3, splat64(24u64 as u64)), v622);
												v629 = lda_u32(add64(a3, splat64(28u64 as u64)), v622);
												v631 = add_r(v627, mul_r(v612, v629));
												v635 = lda_u64(add64(v286, cat_w(add_r(v631, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v622);
												v636 = v635;
												v639 = lda_u64(add64(v286, cat_w(v631, R([vdupq_n_u32(0); 2]))), v622);
												v641 = sub64(v636, v639);
												v642 = { let w0 = l64(v641); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v644 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v642)));
												v648 = lda_u64(add64(v286, cat_w(add_r(v631, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v622);
												v649 = shl64(v648, (7u64 as u32) % 64);
												v651 = orr_r(v649, cat_w(v644, R([vdupq_n_u32(0); 2])));
												v654 = add64(v518, mul64(cat_w(v612, R([vdupq_n_u32(0); 2])), v602));
												v655 = ge64(v654, v521);
												v659 = orr_r(v655, ge64(v520, add64(v654, v602)));
												v660 = and_r(v622, v659);
												v661 = bic_r(v622, v660);
												v663 = ge64(v654, v520);
												v664 = bic_r(v661, v663);
												v668 = shlv64(v651, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v654, v520))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v676 = bsl_w(v622, orr_r(v613, bsl_w(v661, bsl_w(v664, shrv64(v651, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v520, v654))), R([vdupq_n_u32(0); 2]))), splat(63))), v668), splat64(0u64 as u64))), v613);
												v677 = bic_r(v622, v526);
												v678 = any(&v677);
												if v678 {
													v681 = add_r(v612, splat(1u32 as u32));
													(v611, v612, v613) = (v677, v681, v676);
													continue 'l97;
												} else {
													v616 = v676;
													break 'b111;
												}
											} else {
												v616 = v613;
												break 'b111;
											}
										} else {
											v616 = v613;
											break 'b111;
										}
									}
									v617 = bsl_w(v527, v616, v525);
									v618 = orr_r(v526, v527);
									(v293, v294, v295) = (v618, v616, v617);
									break 'b37;
								}
							} else {
								(v293, v294, v295) = (v526, v511, v525);
								break 'b37;
							}
						} else {
							(v293, v294, v295) = (v303, v304, v305);
							break 'b37;
						}
					} else {
						(v293, v294, v295) = (v211, v212, v213);
						break 'b37;
					}
				}
				v296 = bic_r(v214, v293);
				v297 = any(&v296);
				if v297 {
					'b58: {
						v685 = ceq_r(v41, splat(5u32 as u32));
						v686 = and_r(v296, v685);
						v687 = any(&v686);
						if v687 {
							'b63: {
								v691 = lda_u64(add64(a0, splat64(248u64 as u64)), v686);
								v693 = lda_u32(add64(a0, splat64(304u64 as u64)), v686);
								v695 = add64(v691, cat_w(v693, R([vdupq_n_u32(0); 2])));
								v696 = mul_r(splat(8u32 as u32), a5);
								v698 = lda_u32(add64(a0, splat64(312u64 as u64)), v686);
								v701 = add64(v695, cat_w(mul_r(v696, v698), R([vdupq_n_u32(0); 2])));
								v703 = ceq_r(a4, splat(1u32 as u32));
								v704 = and_r(v686, v703);
								v705 = any(&v704);
								if v705 {
									v714 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v715 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v717 = lo::<2, 4>(bsl_w(v704, { let w0 = l64(v714); let w1 = l64(v715); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v718 = add64(v714, splat64(63u64 as u64));
									v720 = add64(bsl_w(v704, { let w0 = l64(v718); let w1 = l64(v715); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v723 = lt64(v720, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v724 = bic_r(v704, v723);
									v726 = bsl_r(v724, v57, (lo::<2, 4>(v720)));
									(v735, v736, v737) = (v704, v717, v294);
									'l62: loop {
										'b83: {
											v738 = any(&v735);
											if v738 {
												v746 = clt_r(v736, v726);
												v747 = and_r(v735, v746);
												v748 = any(&v747);
												if v748 {
													v752 = mul64(cat_w(v736, R([vdupq_n_u32(0); 2])), v715);
													v756 = lda_u64(add64(v701, cat_w(mul_r(splat(8u32 as u32), v736), R([vdupq_n_u32(0); 2]))), v747);
													v757 = v756;
													v759 = sub64(v757, v61);
													v761 = ge64(v752, add64(v714, splat64(64u64 as u64)));
													v765 = orr_r(v761, ge64(v714, add64(v752, v715)));
													v766 = and_r(v747, v765);
													v767 = bic_r(v747, v766);
													v769 = ge64(v752, v714);
													v770 = bic_r(v767, v769);
													v774 = shlv64(v759, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v752, v714))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v782 = bsl_w(v747, orr_r(v737, bsl_w(v767, bsl_w(v770, shrv64(v759, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v714, v752))), R([vdupq_n_u32(0); 2]))), splat(63))), v774), splat64(0u64 as u64))), v737);
													v783 = bic_r(v747, v293);
													v784 = any(&v783);
													if v784 {
														v787 = add_r(v736, splat(1u32 as u32));
														(v735, v736, v737) = (v783, v787, v782);
														continue 'l62;
													} else {
														v740 = v782;
														break 'b83;
													}
												} else {
													v740 = v737;
													break 'b83;
												}
											} else {
												v740 = v737;
												break 'b83;
											}
										}
										v741 = bic_r(v704, v293);
										v742 = bsl_w(v741, v740, v295);
										v743 = orr_r(v293, v741);
										(v729, v730, v731) = (v743, v740, v742);
										break 'b63;
									}
								} else {
									(v729, v730, v731) = (v293, v294, v295);
									break 'b63;
								}
							}
							v732 = bic_r(v686, v729);
							v733 = any(&v732);
							if v733 {
								v791 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v792 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v794 = lo::<2, 4>(bsl_w(v732, { let w0 = l64(v791); let w1 = l64(v792); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v795 = add64(v791, splat64(63u64 as u64));
								v797 = add64(bsl_w(v732, { let w0 = l64(v795); let w1 = l64(v792); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v800 = lt64(v797, cat_w(v49, R([vdupq_n_u32(0); 2])));
								v801 = bic_r(v732, v800);
								v803 = bsl_r(v801, v49, (lo::<2, 4>(v797)));
								(v806, v807, v808) = (v732, v794, v730);
								'l84: loop {
									'b100: {
										v809 = any(&v806);
										if v809 {
											v816 = clt_r(v807, v803);
											v817 = and_r(v806, v816);
											v818 = any(&v817);
											if v818 {
												v821 = i97e36c521e96a079(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v817, a0, a3, v807);
												v822 = v821;
												(v825, v826, v827) = (v817, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v828 = any(&v825);
														if v828 {
															v860 = clt_r(v826, v827);
															v861 = and_r(v825, v860);
															v862 = any(&v861);
															if v862 {
																v866 = R(core::array::from_fn(|r| vshlq_u32(add_r(v826, v827).0[r], vdupq_n_s32(-1))));
																v870 = lda_u64(add64(v701, cat_w(mul_r(splat(8u32 as u32), v866), R([vdupq_n_u32(0); 2]))), v861);
																v873 = lt64s(v870, v822);
																v874 = and_r(v861, v873);
																v875 = bic_r(v861, v873);
																v877 = bsl_r(v874, add_r(v866, splat(1u32 as u32)), v826);
																v878 = bsl_r(v875, v866, v827);
																v879 = bic_r(v861, v729);
																(v825, v826, v827) = (v879, v877, v878);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v830 = bic_r(v817, v729);
													v832 = mul64(cat_w(v807, R([vdupq_n_u32(0); 2])), v792);
													v833 = cat_w(v826, R([vdupq_n_u32(0); 2]));
													v835 = ge64(v832, add64(v791, splat64(64u64 as u64)));
													v839 = orr_r(v835, ge64(v791, add64(v832, v792)));
													v840 = and_r(v830, v839);
													v841 = bic_r(v830, v840);
													v843 = ge64(v832, v791);
													v844 = bic_r(v841, v843);
													v848 = shlv64(v833, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v832, v791))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v856 = bsl_w(v830, orr_r(v808, bsl_w(v841, bsl_w(v844, shrv64(v833, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v791, v832))), R([vdupq_n_u32(0); 2]))), splat(63))), v848), splat64(0u64 as u64))), v808);
													v857 = any(&v830);
													if v857 {
														v882 = add_r(v807, splat(1u32 as u32));
														(v806, v807, v808) = (v830, v882, v856);
														continue 'l84;
													} else {
														v811 = v856;
														break 'b100;
													}
												}
											} else {
												v811 = v808;
												break 'b100;
											}
										} else {
											v811 = v808;
											break 'b100;
										}
									}
									v812 = bsl_w(v732, v811, v731);
									v813 = orr_r(v729, v732);
									(v708, v709) = (v813, v812);
									break 'b58;
								}
							} else {
								(v708, v709) = (v729, v731);
								break 'b58;
							}
						} else {
							(v708, v709) = (v293, v295);
							break 'b58;
						}
					}
					v710 = bic_r(v296, v708);
					v711 = bsl_w(v710, splat64(0u64 as u64), v709);
					v189 = v711;
					break 'b13;
				} else {
					v189 = v295;
					break 'b13;
				}
			} else {
				v189 = v213;
				break 'b13;
			}
		} else {
			v189 = v86;
			break 'b13;
		}
	}
	return v189;
}

