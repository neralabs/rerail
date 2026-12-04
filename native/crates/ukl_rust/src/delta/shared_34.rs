//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_walk`, called.
pub(super) unsafe fn i5513bfd4fc96a61b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: bool, a8: u64) -> R<2> {
	let mut v7: R<2>;
	let mut v23: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u64;
	let mut v48: u64;
	let mut v46: u64;
	let mut v52: u32;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v58: u32;
	let mut v64: bool;
	let mut v83: bool;
	let mut v66: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v104: bool;
	let mut v601: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v121: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v610: u32;
	let mut v611: R<2>;
	let mut v608: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v612: u64;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v264: R<4>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v270: R<4>;
	let mut v272: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v258: R<2>;
	let mut v622: u32;
	let mut v623: R<2>;
	let mut v625: R<4>;
	let mut v629: R<2>;
	let mut v632: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v240: R<2>;
	let mut v279: bool;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v281: R<2>;
	let mut v634: u32;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v330: bool;
	let mut v208: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v218: u32;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: u32;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v321: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<4>;
	let mut v535: R<4>;
	let mut v536: R<4>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<4>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v559: R<4>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v560: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v516: R<2>;
	let mut v562: u32;
	let mut v563: R<2>;
	let mut v565: R<4>;
	let mut v566: R<2>;
	let mut v569: u32;
	let mut v571: R<2>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v582: u32;
	let mut v583: R<2>;
	let mut v585: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v407: R<4>;
	let mut v410: R<4>;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v591: R<4>;
	let mut v593: R<4>;
	let mut v595: R<4>;
	let mut v597: R<2>;
	let mut v422: R<4>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v438: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v451: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v461: R<2>;
	let mut v452: R<2>;
	let mut v492: R<2>;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v498: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v465: R<4>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v480: R<4>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v463: R<2>;
	let mut v490: R<2>;
	'b3: {
		v7 = k;
		v23 = R([vdupq_n_u32(0); 2]);
		v34 = false;
		v36 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if ((v38 == 64u32)) {
			v48 = 18446744073709551615u64;
			break 'b3;
		} else {
			v46 = 1u64.wrapping_shl(((v38 as u64)) as u32).wrapping_sub(1u64);
			v48 = v46;
			break 'b3;
		}
	}
	'b7: {
		if a7 {
			v52 = 0u32;
			'l6: loop {
				(((a6.wrapping_add(((v36.wrapping_add(88u32).wrapping_add(v52) as u64))) as u64)) as *mut u8).write_unaligned(0u8);
				v58 = v36.wrapping_add(152u32);
				(((a6.wrapping_add(((v58.wrapping_add(4u32.wrapping_mul(v52)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v64 = any(&v7);
				if v64 {
					v66 = v52.wrapping_add(1u32);
					if v64 {
						if ((v66 < 64u32)) {
							v52 = v66;
							continue 'l6;
						} else {
							(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v7, a2, v23, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b7;
						}
					} else {
						(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v7, a2, v23, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b7;
					}
				} else {
					(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v7, a2, v23, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b7;
				}
			}
		} else {
			(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v7, a2, v23, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b7;
		}
	}
	'l7: loop {
		'b16: {
			v83 = any(&v74);
			if v83 {
				v89 = ne64(v75, splat64(v48 as u64));
				v90 = and_r(v74, v89);
				v91 = any(&v90);
				if v91 {
					(v96, v97, v98, v99, v100, v101, v102, v103) = (v90, splat(0u32 as u32), v75, v76, v77, v78, v79, splat(if false { u32::MAX } else { 0 }));
					'l19: loop {
						'b29: {
							v104 = any(&v96);
							if v104 {
								v116 = clt_r(v97, splat(v38 as u32));
								v117 = and_r(v96, v116);
								v118 = any(&v117);
								if v118 {
									'b40: {
										v121 = cat_w(v97, R([vdupq_n_u32(0); 2]));
										v125 = ne64(and_r(shrv64(v98, and_r(lo::<2, 4>(v121), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v126 = and_r(v117, v125);
										v127 = bic_r(v117, v126);
										v128 = bic_r(v127, v99);
										v129 = any(&v128);
										if v129 {
											'b46: {
												v132 = fla(cx.fp as u64 + 13056, 4);
												v133 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v128, splat64(a0 as u64), splat64(a1 as u64), v97, v98, v132);
												v134 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(4 * r))));
												v135 = ceq_r(v134, splat(0u32 as u32));
												v136 = v135;
												v137 = bic_r(v128, v136);
												v138 = any(&v137);
												if v138 {
													v150 = i3b472939e6df5325(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v137, a0, a1, v97, v98);
													v152 = bsl_r(v137, ceq_r(v150, R([vdupq_n_u32(0); 2])), v135);
													v155 = v152;
													break 'b46;
												} else {
													v155 = v135;
													break 'b46;
												}
											}
											v156 = v155;
											v157 = and_r(v128, v156);
											v158 = orr_r(v126, v157);
											v159 = bic_r(v128, v158);
											v160 = bic_r(v159, v99);
											v161 = any(&v160);
											if v161 {
												v163 = fla(cx.fp as u64 + 13312, 48);
												v164 = fla(cx.fp as u64 + 14848, 48);
												id375af1f09d98c0c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v160, a0, a1, v97, v98);
												v166 = fla(cx.fp as u64 + 34304, 48);
												cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v160, 48);
												cpy(at((cx.fp as u64 + 13312), iota(0), 48), at((cx.fp as u64 + 14848), iota(0), 48), &v160, 48);
												v169 = fla(cx.fp as u64 + 13356, 48);
												v170 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
												v172 = ceq_r(v170, splat(0u32 as u32));
												v173 = and_r(v160, v172);
												v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v100);
												v175 = orr_r(v99, v173);
												v176 = bic_r(v160, v158);
												v177 = bic_r(v176, v175);
												v178 = any(&v177);
												if v178 {
													'b71: {
														v181 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v177, v163, v101, v102);
														v182 = bsl_w(v177, v181, v101);
														v183 = fla(cx.fp as u64 + 13320, 48);
														v184 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 48);
														v185 = ge64(splat64(4294967295u64 as u64), v102);
														v188 = and_r(v185, ge64(splat64(4294967295u64 as u64), v184));
														v189 = and_r(v177, v188);
														v191 = shr64(mul64(v102, v184), (16u64 as u32) % 64);
														v192 = bic_r(v177, v158);
														v193 = bic_r(v192, v189);
														v194 = any(&v193);
														if v194 {
															v198 = ge64(v102, v184);
															v199 = bic_r(v193, v198);
															v200 = bsl_w(v199, v184, v102);
															v201 = bsl_w(v199, v102, v184);
															v203 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v193, shr64(v200, (16u64 as u32) % 64), v201);
															v204 = bsl_w(v193, v203, v191);
															v207 = v204;
															break 'b71;
														} else {
															v207 = v191;
															break 'b71;
														}
													}
													'b82: {
														v208 = bsl_w(v177, v207, v102);
														if a7 {
															v210 = v36.wrapping_add(88u32);
															v211 = add_r(splat(v210 as u32), v97);
															v213 = add64(splat64(a6 as u64), cat_w(v211, R([vdupq_n_u32(0); 2])));
															v214 = fla(cx.fp as u64 + 13352, 48);
															v215 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
															{ let i = words2(v211); stj_u8(v177, and_r(v215, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v218 = v36.wrapping_add(152u32);
															v220 = add_r(splat(v218 as u32), mul_r(splat(4u32 as u32), v97));
															v222 = add64(splat64(a6 as u64), cat_w(v220, R([vdupq_n_u32(0); 2])));
															v223 = fla(cx.fp as u64 + 13336, 48);
															v224 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															v226 = lt64(splat64(4294967295u64 as u64), v224);
															v227 = bic_r(v177, v226);
															v228 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															{ let i = words2(v220); stj_u32(v177, bsl_r(v227, (lo::<2, 4>(v228)), splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b82;
														} else {
															break 'b82;
														}
													}
													v236 = bsl_w(v177, orr_r(v98, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v121), splat(63)))), v98);
													v237 = bsl_r(v177, splat(if true { u32::MAX } else { 0 }), v103);
													(v141, v142, v143, v144, v145, v146) = (v175, v236, v174, v182, v208, v237);
													break 'b40;
												} else {
													(v141, v142, v143, v144, v145, v146) = (v175, v98, v174, v101, v102, v103);
													break 'b40;
												}
											} else {
												(v141, v142, v143, v144, v145, v146) = (v99, v98, v100, v101, v102, v103);
												break 'b40;
											}
										} else {
											(v141, v142, v143, v144, v145, v146) = (v99, v98, v100, v101, v102, v103);
											break 'b40;
										}
									}
									v147 = bic_r(v117, v141);
									v148 = any(&v147);
									if v148 {
										v240 = bsl_r(v147, add_r(v97, splat(1u32 as u32)), v97);
										(v96, v97, v98, v99, v100, v101, v102, v103) = (v147, v240, v142, v141, v143, v144, v145, v146);
										continue 'l19;
									} else {
										(v106, v107, v108, v109, v110, v111) = (v141, v146, v142, v143, v144, v145);
										break 'b29;
									}
								} else {
									(v106, v107, v108, v109, v110, v111) = (v99, v103, v98, v100, v101, v102);
									break 'b29;
								}
							} else {
								(v106, v107, v108, v109, v110, v111) = (v99, v103, v98, v100, v101, v102);
								break 'b29;
							}
						}
						'b43: {
							v112 = bic_r(v90, v106);
							v113 = any(&v112);
							if v113 {
								v243 = v107;
								v244 = and_r(v112, v243);
								v245 = bic_r(v112, v244);
								v246 = bic_r(v245, v106);
								v247 = any(&v246);
								if v247 {
									v260 = fla(cx.fp as u64 + 13056, 48);
									{ let i = words2(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v262 = fla(cx.fp as u64 + 13064, 48);
									{ let i = words2(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v264 = fla(cx.fp as u64 + 13072, 48);
									{ let i = words2(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v266 = fla(cx.fp as u64 + 13080, 48);
									{ let i = words2(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v268 = fla(cx.fp as u64 + 13088, 48);
									{ let i = words2(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v270 = fla(cx.fp as u64 + 13096, 48);
									{ let i = words2(iota(0)); stj_u32(v246, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v272 = fla(cx.fp as u64 + 13100, 48);
									{ let i = words2(iota(0)); stj_u32(v246, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v276, v277, v278) = (v246, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l49: loop {
										'b61: {
											v279 = any(&v276);
											if v279 {
												v283 = clt_r(v277, splat(v38 as u32));
												v286 = and_r(v283, ceq_r(v278, R([vdupq_n_u32(0); 2])));
												v287 = and_r(v276, v286);
												v288 = any(&v287);
												if v288 {
													'b72: {
														v294 = eq64(and_r(shrv64(v108, and_r(lo::<2, 4>(cat_w(v277, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v295 = v294;
														v296 = and_r(v287, v295);
														v297 = any(&v296);
														if v297 {
															v300 = i9549c5b016c23232(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v296, a0, a1, v277);
															v301 = bsl_r(v296, v300, v294);
															v304 = v301;
															break 'b72;
														} else {
															v304 = v294;
															break 'b72;
														}
													}
													'b83: {
														v305 = v304;
														v306 = and_r(v287, v305);
														v307 = any(&v306);
														if v307 {
															v309 = i3b472939e6df5325(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v306, a0, a1, v277, v108);
															v310 = bsl_r(v306, v309, v304);
															v313 = v310;
															break 'b83;
														} else {
															v313 = v304;
															break 'b83;
														}
													}
													v314 = v313;
													v315 = and_r(v287, v314);
													v316 = bsl_r(v315, splat(if true { u32::MAX } else { 0 }), v278);
													v317 = bic_r(v287, v106);
													v318 = any(&v317);
													if v318 {
														v321 = bsl_r(v317, add_r(v277, splat(1u32 as u32)), v277);
														(v276, v277, v278) = (v317, v321, v316);
														continue 'l49;
													} else {
														v281 = v316;
														break 'b61;
													}
												} else {
													v281 = v278;
													break 'b61;
												}
											} else {
												v281 = v278;
												break 'b61;
											}
										}
										(v324, v325, v326, v327, v328, v329) = (v246, splat(0u32 as u32), v106, v109, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
										'l68: loop {
											'b81: {
												v330 = any(&v324);
												if v330 {
													v340 = clt_r(v325, splat(64u32 as u32));
													v341 = and_r(v324, v340);
													v342 = any(&v341);
													if v342 {
														'b90: {
															v346 = ceq_r(a3, splat(2u32 as u32));
															v347 = and_r(v341, v346);
															v348 = bic_r(v341, v346);
															v349 = v36.wrapping_add(24u32);
															v350 = add_r(splat(v349 as u32), v325);
															v353 = ld_u8(base_on(&v347, 0u64.wrapping_add((v40 as u64))), ix_on(v347, v350), 1);
															v355 = bsl_r(v348, v325, v353);
															v356 = cge_r(v355, splat(v38 as u32));
															v361 = orr_r(v356, ne64(and_r(shrv64(v108, and_r(lo::<2, 4>(cat_w(v355, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v362 = v361;
															v363 = bic_r(v341, v362);
															v364 = any(&v363);
															if v364 {
																v367 = i9549c5b016c23232(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v363, a0, a1, v355);
																v369 = bsl_r(v363, ceq_r(v367, R([vdupq_n_u32(0); 2])), v361);
																v372 = v369;
																break 'b90;
															} else {
																v372 = v361;
																break 'b90;
															}
														}
														'b99: {
															v373 = v372;
															v374 = and_r(v341, v373);
															v375 = bic_r(v341, v374);
															v376 = bic_r(v375, v326);
															v377 = any(&v376);
															if v377 {
																'b101: {
																	v379 = v281;
																	v380 = and_r(v376, v379);
																	v381 = any(&v380);
																	if v381 {
																		v391 = i3b472939e6df5325(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v380, a0, a1, v355, v108);
																		v393 = bsl_r(v380, ceq_r(v391, R([vdupq_n_u32(0); 2])), v281);
																		v396 = v393;
																		break 'b101;
																	} else {
																		v396 = v281;
																		break 'b101;
																	}
																}
																v397 = v396;
																v398 = and_r(v376, v397);
																v399 = orr_r(v374, v398);
																v400 = bic_r(v376, v399);
																v401 = bic_r(v400, v326);
																v402 = any(&v401);
																if v402 {
																	v404 = fla(cx.fp as u64 + 15616, 48);
																	v405 = fla(cx.fp as u64 + 17152, 48);
																	id375af1f09d98c0c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v401, a0, a1, v355, v108);
																	v407 = fla(cx.fp as u64 + 34304, 48);
																	cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v401, 48);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 17152), iota(0), 48), &v401, 48);
																	v410 = fla(cx.fp as u64 + 15660, 48);
																	v411 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																	v413 = ceq_r(v411, splat(0u32 as u32));
																	v414 = and_r(v401, v413);
																	v415 = bsl_r(v414, splat(if false { u32::MAX } else { 0 }), v327);
																	v416 = orr_r(v326, v414);
																	v417 = bic_r(v401, v399);
																	v418 = bic_r(v417, v416);
																	v419 = any(&v418);
																	if v419 {
																		'b115: {
																			v422 = fla(cx.fp as u64 + 18688, 4);
																			v423 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v418, splat64(a0 as u64), splat64(a1 as u64), v355, v108, v422);
																			v424 = cne_r(v423, splat(0u32 as u32));
																			v425 = and_r(v424, splat(1));
																			v427 = ceq_r(v328, splat(4294967295u32 as u32));
																			v428 = bic_r(v418, v427);
																			v429 = any(&v428);
																			if v429 {
																				'b118: {
																					v433 = cne_r(a3, splat(1u32 as u32));
																					v434 = bic_r(v428, v433);
																					v435 = any(&v434);
																					if v435 {
																						'b123: {
																							v445 = and_r(v424, ceq_r(v329, R([vdupq_n_u32(0); 2])));
																							v446 = v445;
																							v447 = bic_r(v434, v446);
																							v448 = any(&v447);
																							if v448 {
																								'b124: {
																									v455 = ceq_r(v425, and_r(v329, splat(1)));
																									v456 = v455;
																									v457 = and_r(v447, v456);
																									v458 = any(&v457);
																									if v458 {
																										v465 = fla(cx.fp as u64 + 19968, 48);
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v457, 48);
																										v467 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v468 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v457, v467, 65536u64);
																										v469 = fla(cx.fp as u64 + 19976, 48);
																										v470 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v471 = add64(v468, v470);
																										v473 = lt64(v471, v468);
																										v474 = bic_r(v457, v473);
																										v475 = bsl_w(v474, v471, splat64(18446744073709551615u64 as u64));
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v457, 48);
																										v477 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v478 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v457, v477, 65536u64);
																										v479 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v480 = add64(v478, v479);
																										v482 = lt64(v480, v478);
																										v483 = bic_r(v457, v482);
																										v486 = bsl_r(v457, lt64(v475, bsl_w(v483, v480, splat64(18446744073709551615u64 as u64))), v455);
																										v489 = v486;
																										break 'b124;
																									} else {
																										v489 = v455;
																										break 'b124;
																									}
																								}
																								v490 = bsl_r(v447, v489, v445);
																								v461 = v490;
																								break 'b123;
																							} else {
																								v461 = v445;
																								break 'b123;
																							}
																						}
																						v463 = bsl_r(v434, and_r(v461, splat(1)), splat((0i64 as i32) as u32));
																						v451 = v463;
																						break 'b118;
																					} else {
																						v451 = splat((0i64 as i32) as u32);
																						break 'b118;
																					}
																				}
																				v452 = bsl_r(v428, v451, splat((1i64 as i32) as u32));
																				v438 = v452;
																				break 'b115;
																			} else {
																				v438 = splat((1i64 as i32) as u32);
																				break 'b115;
																			}
																		}
																		v440 = cne_r(v438, R([vdupq_n_u32(0); 2]));
																		v441 = and_r(v418, v440);
																		v442 = any(&v441);
																		if v442 {
																			v492 = bsl_r(v441, v355, v328);
																			v493 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v441, v493, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v495 = fla(cx.fp as u64 + 15624, 48);
																			v496 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v441, v496, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v498 = fla(cx.fp as u64 + 15632, 48);
																			v499 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v441, v499, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v501 = fla(cx.fp as u64 + 15640, 48);
																			v502 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v441, v502, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v504 = fla(cx.fp as u64 + 15648, 48);
																			v505 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v441, v505, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v507 = fla(cx.fp as u64 + 15656, 48);
																			v508 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u32(v441, v508, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v510 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u32(v441, v510, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v512 = bsl_r(v441, v424, v329);
																			(v384, v385, v386, v387) = (v416, v415, v492, v512);
																			break 'b99;
																		} else {
																			(v384, v385, v386, v387) = (v416, v415, v328, v329);
																			break 'b99;
																		}
																	} else {
																		(v384, v385, v386, v387) = (v416, v415, v328, v329);
																		break 'b99;
																	}
																} else {
																	(v384, v385, v386, v387) = (v326, v327, v328, v329);
																	break 'b99;
																}
															} else {
																(v384, v385, v386, v387) = (v326, v327, v328, v329);
																break 'b99;
															}
														}
														v388 = bic_r(v341, v384);
														v389 = any(&v388);
														if v389 {
															v516 = bsl_r(v388, add_r(v325, splat(1u32 as u32)), v325);
															(v324, v325, v326, v327, v328, v329) = (v388, v516, v384, v385, v386, v387);
															continue 'l68;
														} else {
															(v332, v333, v334, v335) = (v384, v386, v385, v387);
															break 'b81;
														}
													} else {
														(v332, v333, v334, v335) = (v326, v328, v327, v329);
														break 'b81;
													}
												} else {
													(v332, v333, v334, v335) = (v326, v328, v327, v329);
													break 'b81;
												}
											}
											v336 = bic_r(v246, v332);
											v337 = any(&v336);
											if v337 {
												v520 = ceq_r(v333, splat(4294967295u32 as u32));
												v521 = and_r(v336, v520);
												v522 = bsl_r(v521, splat(if false { u32::MAX } else { 0 }), v334);
												v523 = orr_r(v332, v521);
												v524 = bic_r(v336, v244);
												v525 = bic_r(v524, v523);
												v526 = any(&v525);
												if v526 {
													'b100: {
														v530 = ceq_r(v335, R([vdupq_n_u32(0); 2]));
														v531 = and_r(v525, v530);
														v533 = bsl_r(v531, add_r(v80, splat(1u32 as u32)), v80);
														v534 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v525, v260, v110, v111);
														v535 = bsl_w(v525, v534, v110);
														v536 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 48);
														v537 = ge64(splat64(4294967295u64 as u64), v111);
														v540 = and_r(v537, ge64(splat64(4294967295u64 as u64), v536));
														v541 = and_r(v525, v540);
														v543 = shr64(mul64(v111, v536), (16u64 as u32) % 64);
														v544 = bic_r(v525, v244);
														v545 = bic_r(v544, v541);
														v546 = any(&v545);
														if v546 {
															v550 = ge64(v111, v536);
															v551 = bic_r(v545, v550);
															v552 = bsl_w(v551, v536, v111);
															v553 = bsl_w(v551, v111, v536);
															v555 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v545, shr64(v552, (16u64 as u32) % 64), v553);
															v556 = bsl_w(v545, v555, v543);
															v559 = v556;
															break 'b100;
														} else {
															v559 = v543;
															break 'b100;
														}
													}
													'b108: {
														v560 = bsl_w(v525, v559, v111);
														if a7 {
															v562 = v36.wrapping_add(88u32);
															v563 = add_r(splat(v562 as u32), v333);
															v565 = add64(splat64(a6 as u64), cat_w(v563, R([vdupq_n_u32(0); 2])));
															v566 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
															{ let i = words2(v563); stj_u8(v525, and_r(v566, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v569 = v36.wrapping_add(152u32);
															v571 = add_r(splat(v569 as u32), mul_r(splat(4u32 as u32), v333));
															v573 = add64(splat64(a6 as u64), cat_w(v571, R([vdupq_n_u32(0); 2])));
															v574 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															v576 = lt64(splat64(4294967295u64 as u64), v574);
															v577 = bic_r(v525, v576);
															v578 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															{ let i = words2(v571); stj_u32(v525, bsl_r(v577, (lo::<2, 4>(v578)), splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v582 = v36.wrapping_add(24u32);
															v583 = add_r(splat(v582 as u32), v81);
															v585 = add64(splat64(a6 as u64), cat_w(v583, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v583); stj_u8(v525, and_r(v333, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b108;
														} else {
															break 'b108;
														}
													}
													v591 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v333, R([vdupq_n_u32(0); 2]))), splat(63)));
													v593 = bsl_w(v525, orr_r(v82, v591), v82);
													v595 = bsl_w(v525, orr_r(v108, v591), v108);
													v597 = bsl_r(v525, add_r(v81, splat(1u32 as u32)), v81);
													(v250, v251, v252, v253, v254, v255, v256, v257) = (v523, v595, v522, v535, v560, v533, v597, v593);
													break 'b43;
												} else {
													(v250, v251, v252, v253, v254, v255, v256, v257) = (v523, v108, v522, v110, v111, v80, v81, v82);
													break 'b43;
												}
											} else {
												(v250, v251, v252, v253, v254, v255, v256, v257) = (v332, v108, v334, v110, v111, v80, v81, v82);
												break 'b43;
											}
										}
									}
								} else {
									(v250, v251, v252, v253, v254, v255, v256, v257) = (v106, v108, v109, v110, v111, v80, v81, v82);
									break 'b43;
								}
							} else {
								(v250, v251, v252, v253, v254, v255, v256, v257) = (v106, v108, v109, v110, v111, v80, v81, v82);
								break 'b43;
							}
						}
						v258 = bic_r(v90, v250);
						(v74, v75, v76, v77, v78, v79, v80, v81, v82) = (v258, v251, v250, v252, v253, v254, v255, v256, v257);
						continue 'l7;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b26: {
			v85 = bic_r(v7, v76);
			v86 = any(&v85);
			if v86 {
				'b32: {
					if a7 {
						if v86 {
							(v610, v611) = (0u32, v81);
							'l37: loop {
								'b50: {
									v612 = (v610 as u64);
									v616 = eq64(and_r(shr64(v82, (v612 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v617 = and_r(v85, v616);
									v618 = any(&v617);
									if v618 {
										v622 = v36.wrapping_add(24u32);
										v623 = add_r(splat(v622 as u32), v611);
										v625 = add64(splat64(a6 as u64), cat_w(v623, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v623); stj_u8(v617, splat(((v610 as u8)) as u32), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v629 = bsl_r(v617, add_r(v611, splat(1u32 as u32)), v611);
										v632 = v629;
										break 'b50;
									} else {
										v632 = v611;
										break 'b50;
									}
								}
								if v86 {
									v634 = v610.wrapping_add(1u32);
									if v86 {
										if ((v634 < 64u32)) {
											(v610, v611) = (v634, v632);
											continue 'l37;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(((a4 as u64)) as *mut u64).write_unaligned((l64(v78)[last(&v85)] as u64));
				(((a5 as u64)) as *mut u32).write_unaligned((words2(v80)[last(&v85)] as u32));
				(((a8 as u64)) as *mut u32).write_unaligned((words2(v81)[last(&v85)] as u32));
				v608 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v77);
				v601 = v608;
				break 'b26;
			} else {
				v601 = v77;
				break 'b26;
			}
		}
		return v601;
	}
}

/// `wv_end`, called.
pub(super) unsafe fn i55523769d01455a3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v24 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v24 as u32), a3), splat(0u32 as u32))));
		v31 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v31, a4);
		v34 = add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ceq_r(v35, splat(6u32 as u32));
		v40 = ceq_r(orr_r(v36, ceq_r(v35, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
		v41 = and_r(v2, v40);
		v42 = bic_r(v2, v41);
		v43 = any(&v42);
		if v43 {
			v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v32), 1);
			v47 = ceq_r(v45, splat(8u32 as u32));
			v48 = and_r(v42, v47);
			v49 = bsl_r(v48, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v50 = orr_r(v41, v48);
			v51 = bic_r(v42, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v51, a0, v31);
					v59 = ceq_r(v57, splat(0u32 as u32));
					v60 = and_r(v51, v59);
					v61 = bic_r(v51, v59);
					v62 = any(&v60);
					if v62 {
						v66 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v68 = add_r(splat(v66 as u32), mul_r(splat(4u32 as u32), v31));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v68), 1);
						v72 = add_r(v71, splat(44u32 as u32));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v72), 1);
						v78 = v75;
						break 'b8;
					} else {
						v78 = splat(v15 as u32);
						break 'b8;
					}
				}
				'b13: {
					v79 = any(&v61);
					if v79 {
						'b14: {
							v81 = add_r(v32, splat(4u32 as u32));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v81), 1);
							v85 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, v84);
							v86 = bsl_r(v61, v85, splat(4294967295u32 as u32));
							v87 = ceq_r(v86, splat(4294967295u32 as u32));
							v88 = v87;
							v89 = bic_r(v61, v88);
							v90 = any(&v89);
							if v90 {
								v103 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
								v106 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v89, v103), 1);
								v108 = bsl_r(v89, ceq_r(v106, splat(4294967295u32 as u32)), v87);
								v111 = v108;
								break 'b14;
							} else {
								v111 = v87;
								break 'b14;
							}
						}
						v112 = v111;
						v113 = and_r(v61, v112);
						v114 = bsl_r(v113, splat(4294967293u32 as u32), v49);
						v115 = orr_r(v50, v113);
						v116 = bic_r(v61, v115);
						v117 = any(&v116);
						if v117 {
							v122 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
							v125 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v122), 1);
							v126 = bsl_r(v116, v125, v78);
							(v93, v94, v95, v96) = (v115, v126, v114, v86);
							break 'b13;
						} else {
							(v93, v94, v95, v96) = (v115, v78, v114, v86);
							break 'b13;
						}
					} else {
						(v93, v94, v95, v96) = (v50, v78, v49, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v97 = bic_r(v51, v93);
				v98 = any(&v97);
				if v98 {
					v129 = ceq_r(v94, splat(4294967295u32 as u32));
					v130 = v129;
					v131 = bic_r(v97, v130);
					v135 = orr_r(v129, cne_r(R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v136 = and_r(v97, v135);
					v137 = bsl_r(v136, splat(4294967295u32 as u32), v95);
					v138 = orr_r(v93, v136);
					v139 = bic_r(v97, v138);
					v140 = any(&v139);
					if v140 {
						'b23: {
							v143 = cne_r(v96, splat(4294967295u32 as u32));
							v144 = v143;
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								v149 = add_r(v32, splat(12u32 as u32));
								v152 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v145, v149), 1);
								v155 = bsl_r(v145, cne_r(and_r(v152, splat(16777216u32 as u32)), splat(0u32 as u32)), v143);
								v158 = v155;
								break 'b23;
							} else {
								v158 = v143;
								break 'b23;
							}
						}
						'b28: {
							v159 = v158;
							v160 = and_r(v139, v159);
							v161 = any(&v160);
							if v161 {
								'b29: {
									v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(7u32 as u32))));
									v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v160, v166), 1);
									v171 = ceq_r(v169, splat(4294967295u32 as u32));
									v172 = bic_r(v160, v171);
									v173 = any(&v172);
									if v173 {
										v184 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32))));
										v187 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v172, v184), 1);
										v188 = bsl_r(v172, v187, splat(4294967295u32 as u32));
										v191 = v188;
										break 'b29;
									} else {
										v191 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v192 = ceq_r(v191, splat(4294967295u32 as u32));
								v193 = v192;
								v194 = bic_r(v160, v193);
								v198 = orr_r(v192, cne_r(R(core::array::from_fn(|r| vshlq_u32(v191.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v199 = and_r(v160, v198);
								v200 = bsl_r(v199, splat(4294967292u32 as u32), v137);
								v201 = orr_r(v138, v199);
								(v176, v177) = (v201, v200);
								break 'b28;
							} else {
								(v176, v177) = (v138, v137);
								break 'b28;
							}
						}
						v178 = bic_r(v139, v176);
						v179 = any(&v178);
						if v179 {
							v204 = bsl_r(v178, and_r(v94, splat(7)), v177);
							v55 = v204;
							break 'b5;
						} else {
							v55 = v177;
							break 'b5;
						}
					} else {
						v55 = v137;
						break 'b5;
					}
				} else {
					v55 = v95;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `merge_sort_items_n`, called.
pub(super) unsafe fn i555ad0a21f1f347b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: bool;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 46592, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46592), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v37);
	v39 = i2536f954aa1b828e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v10, v16, a5);
	v40 = fla(cx.fp as u64 + 7616, 216);
	v41 = ld_u64(((cx.fp as u64 + 7616)) as *const u8, iota(0), 216);
	v43 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v43);
	v46 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = v38.wrapping_add(432u64);
	v48 = (((cx.fp as u64 + 7616).wrapping_add(first(&v3) as u64 * 216)) as *const u64).read_unaligned();
	v49 = i7cd0d5145186c426(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v48, v44, v46, v47);
	return v39;
}

/// `drop_parts_header`'s chunk of every lane.
pub(super) unsafe fn i565caf06f27234d3(cx: Cx) {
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
	i9d98e48bc559b240(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_encruns`, called.
pub(super) unsafe fn i56659e65a6782403(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v117: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v21 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v30 = a0.wrapping_add(248u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		if ((v21 > 1u32)) {
			v36 = v21;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		v37 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(splat(v36 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v38 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(splat(v36 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v39 = fla(cx.fp as u64 + 12544, 32);
		v40 = add_r(splat(v23 as u32), v37);
		v41 = fla(cx.fp as u64 + 13568, 32);
		ifea37ccd88070bce(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v30, v40, 0u32, 0u32);
		v43 = fla(cx.fp as u64 + 22528, 32);
		cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 22528), iota(0), 32), &v1, 32);
		cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v1, 32);
		v46 = mul_r(splat(4u32 as u32), v37);
		v49 = add_r(splat(v25 as u32), mul_r(v46, splat(v27.wrapping_add(1u32) as u32)));
		v52 = add_r(splat(v29 as u32), mul_r(mul_r(splat(8u32 as u32), v37), splat(v27 as u32)));
		v54 = ceq_r(v38, splat(0u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = fla(cx.fp as u64 + 17408, 104);
			cpy(at((cx.fp as u64 + 17408), iota(0), 104), [(v30 as u64); 8], &v55, 104);
			v60 = fla(cx.fp as u64 + 17448, 104);
			v61 = ld_u32(((cx.fp as u64 + 17448)) as *const u8, iota(0), 104);
			v62 = fla(cx.fp as u64 + 17504, 104);
			v63 = ld_u32(((cx.fp as u64 + 17504)) as *const u8, iota(0), 104);
			v70 = add_r(add_r(v61, mul_r(add_r(mul_r(add_r(mul_r(v40, v63), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
			v73 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v55, v70), 1);
			v75 = add_r(v49, mul_r(splat(4u32 as u32), v73));
			{ let i = words2(v75); stj_u32(v55, splat(v27 as u32), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v81 = mul_r(v38, splat(128u32 as u32));
	v82 = add_r(v81, splat(128u32 as u32));
	v84 = clt_r(splat(v27 as u32), v82);
	v85 = bic_r(v1, v84);
	v86 = bsl_r(v85, v82, splat(v27 as u32));
	v88 = cge_r(v81, v86);
	v89 = and_r(v1, v88);
	v90 = bic_r(v1, v89);
	v91 = any(&v90);
	if v91 {
		'b11: {
			v93 = fla(cx.fp as u64 + 17408, 104);
			cpy(at((cx.fp as u64 + 17408), iota(0), 104), [(v30 as u64); 8], &v90, 104);
			v95 = fla(cx.fp as u64 + 17444, 104);
			v96 = ld_u32(((cx.fp as u64 + 17444)) as *const u8, iota(0), 104);
			v97 = fla(cx.fp as u64 + 17496, 104);
			v98 = ld_u32(((cx.fp as u64 + 17496)) as *const u8, iota(0), 104);
			v105 = add_r(add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(v40, v98), v38), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32));
			v108 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v90, v105), 1);
			v110 = cgt_r(v81, splat(0u32 as u32));
			v111 = and_r(v90, v110);
			v112 = bic_r(v90, v110);
			v113 = any(&v111);
			if v113 {
				v117 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v111, splat64(a0 as u64), v39, sub_r(v81, splat(1u32 as u32)));
				v120 = v117;
				break 'b11;
			} else {
				v120 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v121 = bsl_w(v112, splat64((0i64 as i64) as u64), v120);
		(v123, v124, v125, v126) = (v90, v81, v121, v108);
		'l12: loop {
			v127 = any(&v123);
			if v127 {
				v130 = clt_r(v124, v86);
				v131 = and_r(v123, v130);
				v132 = any(&v131);
				if v132 {
					'b19: {
						v135 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v131, splat64(a0 as u64), v39, v124);
						v136 = ceq_r(v124, splat(0u32 as u32));
						v139 = orr_r(v136, ne64(v135, v125));
						v140 = and_r(v131, v139);
						v141 = any(&v140);
						if v141 {
							v145 = add_r(v49, mul_r(splat(4u32 as u32), v126));
							{ let i = words2(v145); stj_u32(v140, v124, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v150 = add_r(v52, mul_r(splat(8u32 as u32), v126));
							{ let i = words2(v150); stj_u64(v140, v135, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v155 = bsl_r(v140, add_r(v126, splat(1u32 as u32)), v126);
							v158 = v155;
							break 'b19;
						} else {
							v158 = v126;
							break 'b19;
						}
					}
					v159 = bsl_w(v131, v135, v125);
					v160 = bic_r(v131, v89);
					v161 = any(&v160);
					if v161 {
						v164 = bsl_r(v160, add_r(v124, splat(1u32 as u32)), v124);
						(v123, v124, v125, v126) = (v160, v164, v159, v158);
						continue 'l12;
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
	} else {
		return ;
	}
}

/// `wv_same`, called.
pub(super) unsafe fn i56e63b452d6b4ce5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: R<2>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v28, a11);
		v30 = i0a7042ef24852936(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = add_r(a8, splat(8u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v40), 1);
			v45 = bsl_r(v33, ceq_r(v39, v43), v31);
			(v48, v49, v50) = (v1, splat(0u32 as u32), v45);
			break 'b3;
		} else {
			(v48, v49, v50) = (v1, splat(0u32 as u32), v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v51 = any(&v48);
			if v51 {
				v55 = add_r(a8, splat(8u32 as u32));
				v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v48, v55), 1);
				v61 = and_r(clt_r(v49, v58), v50);
				v62 = and_r(v48, v61);
				v63 = any(&v62);
				if v63 {
					v66 = (words2(v49)[first(&v62)] as u32);
					v67 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v66);
					v68 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a10, v29, v66);
					v70 = bsl_r(v62, eq64(v67, v68), v50);
					if v63 {
						v74 = bsl_r(v62, add_r(v49, splat(1u32 as u32)), v49);
						(v48, v49, v50) = (v62, v74, v70);
						continue 'l3;
					} else {
						v53 = v70;
						break 'b8;
					}
				} else {
					v53 = v50;
					break 'b8;
				}
			} else {
				v53 = v50;
				break 'b8;
			}
		}
		return v53;
	}
}

/// `k0_pass_place_items_n`, called.
pub(super) unsafe fn i56e6e22961968776(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `ch_arg`, called.
pub(super) unsafe fn i56f8eacaf0eb5aa5(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 8192, 368);
			v23 = fla(cx.fp as u64 + 19968, 368);
			i01dfe16b667c1dbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 63488, 368);
			cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v0, 368);
			v28 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, a4), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, cat_w(a5, R([vdupq_n_u32(0); 2]))), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `semi_change_header`'s chunk of every lane.
pub(super) unsafe fn i572a2fe28090d949(cx: Cx) {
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
	i82977ed51ce88105(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_parent`, called.
pub(super) unsafe fn i575031d86d7c8eba(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v6 = a0.wrapping_add(8u64);
	v7 = (((v6 as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(32u64);
	v9 = (((v6 as u64)) as *const u64).read_unaligned();
	v10 = id27c6aef77693a43(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, a1);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `text_same`, called.
pub(super) unsafe fn i575f1a94419e4808(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v48: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla(cx.fp as u64 + 1536, 40);
			v22 = fla(cx.fp as u64 + 8448, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a0), &v1, 24);
			v24 = fla(cx.fp as u64 + 8472, 40);
			v26 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			{ let i = words2(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v28 = fla(cx.fp as u64 + 8476, 40);
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v30 = fla(cx.fp as u64 + 8480, 40);
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v32 = fla(cx.fp as u64 + 8484, 40);
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v34 = fla(cx.fp as u64 + 9728, 40);
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v36 = fla(cx.fp as u64 + 2816, 40);
			cpy(at((cx.fp as u64 + 2816), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 1536), iota(0), 40), at((cx.fp as u64 + 2816), iota(0), 40), &v1, 40);
			v39 = fla(cx.fp as u64 + 4096, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a1), &v1, 24);
			v42 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
			{ let i = words2(iota(0)); stj_u32(v1, v42, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v48 = fla(cx.fp as u64 + 5376, 40);
			cpy(at((cx.fp as u64 + 5376), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 4096), iota(0), 40), at((cx.fp as u64 + 5376), iota(0), 40), &v1, 40);
			(v56, v57, v58) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				v59 = i1f86c3871da13c39(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v21);
				v60 = i1f86c3871da13c39(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v39);
				v62 = cne_r(v59, v60);
				v63 = and_r(v56, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v57);
				v65 = orr_r(v58, v63);
				v66 = bic_r(v56, v65);
				v68 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v59.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v69 = and_r(v66, v68);
				v71 = bsl_r(v69, ceq_r(v59, splat((-1i64 as i32) as u32)), v64);
				v72 = orr_r(v65, v69);
				v73 = bic_r(v56, v72);
				v74 = any(&v73);
				if v74 {
					(v56, v57, v58) = (v73, v71, v72);
					continue 'l3;
				} else {
					v54 = v71;
					break 'b4;
				}
			}
		} else {
			v52 = ib235320345c66878(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14);
			v54 = v52;
			break 'b4;
		}
	}
	return v54;
}

/// `sk_reading`, called.
pub(super) unsafe fn i577934c5780ffeda(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v71: u32;
	let mut v79: R<4>;
	let mut v80: u32;
	let mut v103: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v198: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v213: bool;
	let mut v205: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v181: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v422: u64;
	let mut v427: R<2>;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v248: R<4>;
	let mut v251: R<4>;
	let mut v254: R<4>;
	let mut v281: bool;
	let mut v273: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v257: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v318: R<4>;
	let mut v321: R<4>;
	let mut v322: bool;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v345: R<2>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v326: R<4>;
	let mut v350: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v367: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v383: R<4>;
	let mut v391: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v403: R<4>;
	let mut v388: R<4>;
	'b5: {
		v8 = k;
		v24 = fla(cx.fp as u64 + 1024, 24);
		{ let i = words2(iota(0)); stj_u64(v8, splat64(a0 as u64), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1032, 24);
		{ let i = words2(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v28 = fla(cx.fp as u64 + 1036, 24);
		{ let i = words2(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64 + 1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 1040, 24);
		{ let i = words2(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v32 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v24);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				v41 = v40;
				v42 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<2, 4>(eor_r(v83, sub64(R([vdupq_n_u32(0); 4]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 4]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
			v105 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 2]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, splat64(0u64 as u64), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(v146, v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v162 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v181 = bsl_w(v176, add64(v146, splat64(1u64 as u64)), v146);
											(v145, v146, v147, v148) = (v176, v181, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v185 = ceq_r(v41, splat(1u32 as u32));
							v186 = and_r(v126, v185);
							v187 = bic_r(v126, v185);
							v188 = any(&v186);
							if v188 {
								v198 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v186, v24);
								(v207, v208, v209, v210, v211, v212) = (v186, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v213 = any(&v207);
										if v213 {
											v222 = lt64(v208, v104);
											v223 = v222;
											v224 = and_r(v207, v223);
											v225 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v227 = and_r(v222, v225);
											v228 = and_r(v207, v227);
											v229 = any(&v228);
											if v229 {
												'b62: {
													v232 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v228, v24);
													v234 = bsl_w(v228, add64(v209, v232), v209);
													v235 = lt64(splat64(0u64 as u64), v208);
													v237 = and_r(v235, eq64(v232, splat64(0u64 as u64)));
													v240 = orr_r(v237, ge64(v234, splat64(4096u64 as u64)));
													v241 = and_r(v228, v240);
													v242 = bsl_r(v241, splat(if false { u32::MAX } else { 0 }), v210);
													v243 = orr_r(v211, v241);
													v244 = bic_r(v228, v243);
													v245 = any(&v244);
													if v245 {
														v248 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v244, v24);
														v251 = bsl_w(v244, add64(v212, mul64(v248, v248)), v212);
														v254 = v251;
														break 'b62;
													} else {
														v254 = v212;
														break 'b62;
													}
												}
												if v245 {
													v257 = bsl_w(v244, add64(v208, splat64(1u64 as u64)), v208);
													(v207, v208, v209, v210, v211, v212) = (v244, v257, v234, v242, v243, v254);
													continue 'l41;
												} else {
													(v215, v216, v217) = (v243, v242, v254);
													break 'b55;
												}
											} else {
												(v215, v216, v217) = (v211, v210, v212);
												break 'b55;
											}
										} else {
											(v215, v216, v217) = (v211, v210, v212);
											break 'b55;
										}
									}
									v218 = bic_r(v186, v215);
									v220 = bsl_w(v218, v104, v140);
									(v201, v202, v203, v204) = (v216, v215, v220, v217);
									break 'b42;
								}
							} else {
								(v201, v202, v203, v204) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v205 = any(&v187);
						if v205 {
							'b61: {
								v261 = ceq_r(v41, splat(2u32 as u32));
								v262 = and_r(v187, v261);
								v263 = bic_r(v187, v261);
								v264 = any(&v262);
								if v264 {
									(v275, v276, v277, v278, v279, v280) = (v262, splat64(0u64 as u64), v201, v202, v203, v204);
									'l60: loop {
										'b71: {
											v281 = any(&v275);
											if v281 {
												v294 = lt64(v276, v104);
												v295 = v294;
												v296 = and_r(v275, v295);
												v297 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
												v299 = and_r(v294, v297);
												v300 = and_r(v275, v299);
												v301 = any(&v300);
												if v301 {
													v304 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v300, v24);
													v305 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v300, v24);
													v307 = ge64(v304, splat64(4294967296u64 as u64));
													v308 = and_r(v300, v307);
													v309 = bsl_r(v308, splat(if false { u32::MAX } else { 0 }), v277);
													v310 = orr_r(v278, v308);
													v311 = bic_r(v300, v310);
													v313 = lt64(splat64(0u64 as u64), v305);
													v314 = and_r(v311, v313);
													v318 = bsl_w(v314, add64(v279, splat64(1u64 as u64)), v279);
													v321 = bsl_w(v314, add64(v280, mul64(v305, v305)), v280);
													v322 = any(&v311);
													if v322 {
														v326 = bsl_w(v311, add64(v276, splat64(1u64 as u64)), v276);
														(v275, v276, v277, v278, v279, v280) = (v311, v326, v309, v310, v318, v321);
														continue 'l60;
													} else {
														(v283, v284, v285, v286) = (v310, v309, v318, v321);
														break 'b71;
													}
												} else {
													(v283, v284, v285, v286) = (v278, v277, v279, v280);
													break 'b71;
												}
											} else {
												(v283, v284, v285, v286) = (v278, v277, v279, v280);
												break 'b71;
											}
										}
										v287 = bic_r(v262, v283);
										v289 = lt64(splat64(1024u64 as u64), v104);
										v290 = and_r(v287, v289);
										v291 = bsl_r(v290, splat(if false { u32::MAX } else { 0 }), v284);
										v292 = orr_r(v283, v290);
										(v269, v270, v271, v272) = (v291, v292, v285, v286);
										break 'b61;
									}
								} else {
									(v269, v270, v271, v272) = (v201, v202, v203, v204);
									break 'b61;
								}
							}
							v273 = any(&v263);
							if v273 {
								'b77: {
									v330 = ceq_r(v41, splat(3u32 as u32));
									v331 = and_r(v263, v330);
									v332 = bic_r(v263, v330);
									v333 = any(&v331);
									if v333 {
										(v345, v346, v347, v348, v349) = (v331, splat64(0u64 as u64), splat64(0u64 as u64), v269, v270);
										'l76: loop {
											'b82: {
												v350 = any(&v345);
												if v350 {
													v357 = lt64(v346, v104);
													v358 = v357;
													v359 = and_r(v345, v358);
													v360 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
													v362 = and_r(v357, v360);
													v363 = and_r(v345, v362);
													v364 = any(&v363);
													if v364 {
														'b87: {
															v367 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v363, v24);
															v369 = bsl_w(v363, add64(v347, v367), v347);
															v370 = lt64(splat64(0u64 as u64), v346);
															v372 = and_r(v370, eq64(v367, splat64(0u64 as u64)));
															v375 = orr_r(v372, ge64(v369, splat64(8192u64 as u64)));
															v376 = and_r(v363, v375);
															v377 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v348);
															v378 = orr_r(v349, v376);
															v379 = bic_r(v363, v378);
															v380 = any(&v379);
															if v380 {
																v383 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v379, v24);
																break 'b87;
															} else {
																break 'b87;
															}
														}
														if v380 {
															v388 = bsl_w(v379, add64(v346, splat64(1u64 as u64)), v346);
															(v345, v346, v347, v348, v349) = (v379, v388, v369, v377, v378);
															continue 'l76;
														} else {
															(v352, v353) = (v378, v377);
															break 'b82;
														}
													} else {
														(v352, v353) = (v349, v348);
														break 'b82;
													}
												} else {
													(v352, v353) = (v349, v348);
													break 'b82;
												}
											}
											v354 = bic_r(v331, v352);
											v355 = any(&v354);
											if v355 {
												v391 = i2b0d8bde26a6041b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v354, v66, v67, v42);
												v393 = bsl_w(v354, v391, v271);
												v394 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v354, v42, v42);
												v396 = lt64(v103, v42);
												v397 = bic_r(v354, v396);
												v399 = lt64(v394, v103);
												v400 = bic_r(v397, v399);
												v403 = bsl_w(v354, bsl_w(v397, bsl_w(v400, v103, v394), v42), v272);
												(v338, v339, v340, v341) = (v353, v352, v393, v403);
												break 'b77;
											} else {
												(v338, v339, v340, v341) = (v353, v352, v271, v272);
												break 'b77;
											}
										}
									} else {
										(v338, v339, v340, v341) = (v269, v270, v271, v272);
										break 'b77;
									}
								}
								v342 = bsl_r(v332, splat(if false { u32::MAX } else { 0 }), v338);
								v343 = orr_r(v339, v332);
								(v191, v192, v193, v194) = (v343, v342, v340, v341);
								break 'b38;
							} else {
								(v191, v192, v193, v194) = (v270, v269, v271, v272);
								break 'b38;
							}
						} else {
							(v191, v192, v193, v194) = (v202, v201, v203, v204);
							break 'b38;
						}
					} else {
						(v191, v192, v193, v194) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v195 = bic_r(v110, v191);
				v196 = any(&v195);
				if v196 {
					v406 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v407 = ceq_r(v406, R([vdupq_n_u32(0); 2]));
					v408 = v407;
					v409 = bic_r(v195, v408);
					v410 = ld_u32(((cx.fp as u64 + 1032)) as *const u8, iota(0), 24);
					v413 = orr_r(v407, cne_r(v410, a2));
					v414 = and_r(v195, v413);
					v415 = bsl_r(v414, splat(if false { u32::MAX } else { 0 }), v192);
					v416 = orr_r(v191, v414);
					v417 = bic_r(v195, v416);
					v418 = any(&v417);
					if v418 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v42)[last(&v417)] as u64));
						v422 = a3.wrapping_add(8u64);
						(((v422 as u64)) as *mut u64).write_unaligned((l64(v193)[last(&v417)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v194)[last(&v417)] as u64));
						v427 = bsl_r(v417, splat(if true { u32::MAX } else { 0 }), v415);
						v45 = v427;
						break 'b5;
					} else {
						v45 = v415;
						break 'b5;
					}
				} else {
					v45 = v192;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `wave_head_scan`'s chunk of every lane.
pub(super) unsafe fn i57b963582c69edbb(cx: Cx) {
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
	i4661005bd162b259(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_mode`, called.
pub(super) unsafe fn i57d6d5c50b0a6d2e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v164: u32;
	let mut v167: R<4>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = (((a1.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ib8e9e376c65e44f0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = ib8e9e376c65e44f0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, splat64(((v33 as i64)) as u64)));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = ib8e9e376c65e44f0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, splat64(((v33 as i64)) as u64)));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					'b22: {
						v159 = bic_r(v115, v157);
						if ((v33 == 0u32)) {
							v164 = 0u32;
							break 'b22;
						} else {
							v164 = 3u32;
							break 'b22;
						}
					}
					v167 = bsl_w(v159, splat64((((v164 as u64)).wrapping_shl(32u64 as u32)) as u64), v158);
					v69 = v167;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `desc_row`, called.
pub(super) unsafe fn i5826811435dfa30a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `semi_change_header_items`'s chunk of every lane.
pub(super) unsafe fn i5831a074ed39b2b1(cx: Cx) {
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
	i1e201d174a398214(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_clear`'s chunk of every lane.
pub(super) unsafe fn i58723ce80f1c1eee(cx: Cx) {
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
	ie3ff9edb75f6713e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

