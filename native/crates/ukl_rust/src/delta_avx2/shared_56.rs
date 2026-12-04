//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f5526838c466bac(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: u64, a5: u64, a6: u64, a7: bool, a8: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v23: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u64;
	let mut v48: u64;
	let mut v46: u64;
	let mut v52: u32;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v58: u32;
	let mut v64: bool;
	let mut v83: bool;
	let mut v66: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v104: bool;
	let mut v601: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v121: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v608: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v612: u64;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v258: R<1>;
	let mut v622: u32;
	let mut v623: R<1>;
	let mut v625: R<2>;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v240: R<1>;
	let mut v279: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v281: R<1>;
	let mut v634: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v330: bool;
	let mut v208: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: u32;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: u32;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v321: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<2>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v559: R<2>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v560: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v516: R<1>;
	let mut v562: u32;
	let mut v563: R<1>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v569: u32;
	let mut v571: R<1>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v582: u32;
	let mut v583: R<1>;
	let mut v585: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v591: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v597: R<1>;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v438: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v451: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v461: R<1>;
	let mut v452: R<1>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v463: R<1>;
	let mut v490: R<1>;
	'b3: {
		v7 = k;
		v23 = R([vdupq_n_u32(0); 1]);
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
										v121 = cat_w(v97, R([vdupq_n_u32(0); 1]));
										v125 = ne64(and_r(shrv64(v98, and_r(lo::<1, 2>(v121), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v126 = and_r(v117, v125);
										v127 = bic_r(v117, v126);
										v128 = bic_r(v127, v99);
										v129 = any(&v128);
										if v129 {
											'b46: {
												v132 = fla(cx.fp as u64 + 13056, 4);
												v133 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v128, splat64(a0 as u64), splat64(a1 as u64), v97, v98, v132);
												v134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(8 * r))));
												v135 = ceq_r(v134, splat(0u32 as u32));
												v136 = v135;
												v137 = bic_r(v128, v136);
												v138 = any(&v137);
												if v138 {
													v150 = if1219f987f4bf0cf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v137, a0, a1, v97, v98);
													v152 = bsl_r(v137, ceq_r(v150, R([vdupq_n_u32(0); 1])), v135);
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
												ia8591ffb4c0d9920(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v160, a0, a1, v97, v98);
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
														v181 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v177, v163, v101, v102);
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
															v203 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v193, shr64(v200, (16u64 as u32) % 64), v201);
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
															v213 = add64(splat64(a6 as u64), cat_w(v211, R([vdupq_n_u32(0); 1])));
															v214 = fla(cx.fp as u64 + 13352, 48);
															v215 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
															{ let i = words1(v211); stj_u8(v177, and_r(v215, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v218 = v36.wrapping_add(152u32);
															v220 = add_r(splat(v218 as u32), mul_r(splat(4u32 as u32), v97));
															v222 = add64(splat64(a6 as u64), cat_w(v220, R([vdupq_n_u32(0); 1])));
															v223 = fla(cx.fp as u64 + 13336, 48);
															v224 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															v226 = lt64(splat64(4294967295u64 as u64), v224);
															v227 = bic_r(v177, v226);
															v228 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															{ let i = words1(v220); stj_u32(v177, bsl_r(v227, (lo::<1, 2>(v228)), splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b82;
														} else {
															break 'b82;
														}
													}
													v236 = bsl_w(v177, orr_r(v98, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v121), splat(63)))), v98);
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
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v262 = fla(cx.fp as u64 + 13064, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v264 = fla(cx.fp as u64 + 13072, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v266 = fla(cx.fp as u64 + 13080, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v268 = fla(cx.fp as u64 + 13088, 48);
									{ let i = words1(iota(0)); stj_u64(v246, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v270 = fla(cx.fp as u64 + 13096, 48);
									{ let i = words1(iota(0)); stj_u32(v246, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v272 = fla(cx.fp as u64 + 13100, 48);
									{ let i = words1(iota(0)); stj_u32(v246, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v276, v277, v278) = (v246, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l49: loop {
										'b61: {
											v279 = any(&v276);
											if v279 {
												v283 = clt_r(v277, splat(v38 as u32));
												v286 = and_r(v283, ceq_r(v278, R([vdupq_n_u32(0); 1])));
												v287 = and_r(v276, v286);
												v288 = any(&v287);
												if v288 {
													'b72: {
														v294 = eq64(and_r(shrv64(v108, and_r(lo::<1, 2>(cat_w(v277, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v295 = v294;
														v296 = and_r(v287, v295);
														v297 = any(&v296);
														if v297 {
															v300 = i8a0190de4c15ab42(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v296, a0, a1, v277);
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
															v309 = if1219f987f4bf0cf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v306, a0, a1, v277, v108);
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
															v361 = orr_r(v356, ne64(and_r(shrv64(v108, and_r(lo::<1, 2>(cat_w(v355, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v362 = v361;
															v363 = bic_r(v341, v362);
															v364 = any(&v363);
															if v364 {
																v367 = i8a0190de4c15ab42(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v363, a0, a1, v355);
																v369 = bsl_r(v363, ceq_r(v367, R([vdupq_n_u32(0); 1])), v361);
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
																		v391 = if1219f987f4bf0cf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v380, a0, a1, v355, v108);
																		v393 = bsl_r(v380, ceq_r(v391, R([vdupq_n_u32(0); 1])), v281);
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
																	ia8591ffb4c0d9920(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v401, a0, a1, v355, v108);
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
																			v423 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v418, splat64(a0 as u64), splat64(a1 as u64), v355, v108, v422);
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
																							v445 = and_r(v424, ceq_r(v329, R([vdupq_n_u32(0); 1])));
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
																										v468 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v457, v467, 65536u64);
																										v469 = fla(cx.fp as u64 + 19976, 48);
																										v470 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v471 = add64(v468, v470);
																										v473 = lt64(v471, v468);
																										v474 = bic_r(v457, v473);
																										v475 = bsl_w(v474, v471, splat64(18446744073709551615u64 as u64));
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v457, 48);
																										v477 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v478 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v457, v477, 65536u64);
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
																		v440 = cne_r(v438, R([vdupq_n_u32(0); 1]));
																		v441 = and_r(v418, v440);
																		v442 = any(&v441);
																		if v442 {
																			v492 = bsl_r(v441, v355, v328);
																			v493 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v493, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v495 = fla(cx.fp as u64 + 15624, 48);
																			v496 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v496, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v498 = fla(cx.fp as u64 + 15632, 48);
																			v499 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v499, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v501 = fla(cx.fp as u64 + 15640, 48);
																			v502 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v502, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v504 = fla(cx.fp as u64 + 15648, 48);
																			v505 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v441, v505, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v507 = fla(cx.fp as u64 + 15656, 48);
																			v508 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v441, v508, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v510 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v441, v510, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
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
														v530 = ceq_r(v335, R([vdupq_n_u32(0); 1]));
														v531 = and_r(v525, v530);
														v533 = bsl_r(v531, add_r(v80, splat(1u32 as u32)), v80);
														v534 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v525, v260, v110, v111);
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
															v555 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v545, shr64(v552, (16u64 as u32) % 64), v553);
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
															v565 = add64(splat64(a6 as u64), cat_w(v563, R([vdupq_n_u32(0); 1])));
															v566 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
															{ let i = words1(v563); stj_u8(v525, and_r(v566, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v569 = v36.wrapping_add(152u32);
															v571 = add_r(splat(v569 as u32), mul_r(splat(4u32 as u32), v333));
															v573 = add64(splat64(a6 as u64), cat_w(v571, R([vdupq_n_u32(0); 1])));
															v574 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															v576 = lt64(splat64(4294967295u64 as u64), v574);
															v577 = bic_r(v525, v576);
															v578 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															{ let i = words1(v571); stj_u32(v525, bsl_r(v577, (lo::<1, 2>(v578)), splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v582 = v36.wrapping_add(24u32);
															v583 = add_r(splat(v582 as u32), v81);
															v585 = add64(splat64(a6 as u64), cat_w(v583, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v583); stj_u8(v525, and_r(v333, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b108;
														} else {
															break 'b108;
														}
													}
													v591 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v333, R([vdupq_n_u32(0); 1]))), splat(63)));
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
										v625 = add64(splat64(a6 as u64), cat_w(v623, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v623); stj_u8(v617, splat(((v610 as u8)) as u32), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				(((a5 as u64)) as *mut u32).write_unaligned((words1(v80)[last(&v85)] as u32));
				(((a8 as u64)) as *mut u32).write_unaligned((words1(v81)[last(&v85)] as u32));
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

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f757b8465f9ba55(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i22c400829488634b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `po_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fd042d7d6ba9bf6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v171: R<1>;
	let mut v174: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v214: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v23 = fla(cx.fp as u64 + 9472, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v25 = fla(cx.fp as u64 + 9480, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 9488, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 9496, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 9504, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v33 = fla(cx.fp as u64 + 9512, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v35 = fla(cx.fp as u64 + 9516, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v37 = i2075be578262df09(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v38 = fla(cx.fp as u64 + 11264, 4);
		v39 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, v38);
		v40 = add64(a1, splat64(16u64 as u64));
		v41 = lda_u64(v40, v3);
		v42 = add64(a1, splat64(56u64 as u64));
		v43 = lda_u32(v42, v3);
		v44 = add_r(v43, splat(1448u32 as u32));
		v49 = lda_u32(add64(v41, cat_w(add_r(v44, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
		v50 = ceq_r(v49, v39);
		v51 = lda_u64(v40, v3);
		v52 = lda_u32(v42, v3);
		v53 = add_r(v52, splat(936u32 as u32));
		v58 = lda_u64(add64(v51, cat_w(add_r(v53, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
		v59 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v60 = ceq_r(v59, R([vdupq_n_u32(0); 1]));
		v61 = v60;
		v62 = and_r(v3, v61);
		v63 = any(&v62);
		if v63 {
			v65 = i9017afc2bc26339f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v62, a0, a1, a2);
			v66 = lda_u64(a1, v62);
			v68 = lda_u32(add64(v66, splat64(424u64 as u64)), v62);
			v71 = bsl_r(v62, eq64(v65, cat_w(v68, R([vdupq_n_u32(0); 1]))), v60);
			v74 = v71;
			break 'b3;
		} else {
			v74 = v60;
			break 'b3;
		}
	}
	'b6: {
		v75 = v74;
		v76 = and_r(v3, v75);
		v77 = any(&v76);
		if v77 {
			{ let i = words1(iota(0)); stj_u32(v76, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v80 = v50;
			v81 = and_r(v76, v80);
			v82 = bic_r(v76, v80);
			v84 = lt64(v58, splat64(65536u64 as u64));
			v85 = bic_r(v81, v84);
			{ let i = words1(iota(0)); stj_u64(v76, bsl_w(v82, splat64(65536u64 as u64), bsl_w(v85, splat64(65536u64 as u64), v58)), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v76, orr_r(bsl_r(v82, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v92 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v76, v92, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v94 = fla(cx.fp as u64 + 14336, 48);
			cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v76, 48);
			v98 = v76;
			break 'b6;
		} else {
			v98 = v15;
			break 'b6;
		}
	}
	v99 = bic_r(v3, v98);
	v100 = any(&v99);
	if v100 {
		'b11: {
			v102 = fla(cx.fp as u64 + 12544, 4);
			v103 = fla(cx.fp as u64 + 12800, 4);
			v104 = i09ee20f8e32a922f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v99, a0, a1, a2, v102, v103);
			v105 = ceq_r(v104, splat(4294967295u32 as u32));
			v106 = v105;
			v107 = and_r(v99, v106);
			v108 = any(&v107);
			if v108 {
				v111 = lda_u64(a1, v107);
				v112 = i17ba69fe83fbec5b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, a0, a1, a2);
				v113 = i2075be578262df09(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, a0, a1, a2);
				v114 = i0094954b5bae17ba(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, v111, v112, v113);
				v116 = bsl_r(v107, cne_r(v114, splat(4294967295u32 as u32)), v105);
				v119 = v116;
				break 'b11;
			} else {
				v119 = v105;
				break 'b11;
			}
		}
		v120 = v119;
		v121 = and_r(v99, v120);
		v122 = fla(cx.fp as u64 + 14336, 48);
		cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v121, 48);
		v124 = orr_r(v98, v121);
		v125 = bic_r(v99, v124);
		v126 = any(&v125);
		if v126 {
			'b18: {
				v128 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
				v130 = cne_r(v128, splat(4294967295u32 as u32));
				v131 = and_r(v125, v130);
				v132 = bic_r(v125, v130);
				v133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
				v134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12544)) as *const u32).add(8 * r))));
				v135 = bsl_r(v132, v134, v133);
				v136 = fla(cx.fp as u64 + 11520, 4);
				v137 = i8e9b3ea99df132b5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, v37, v39, v136);
				{ let i = words1(iota(0)); stj_u32(v125, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v139 = i413350abd7c330be(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, v135, splat64(0u64 as u64), splat(0u32 as u32));
				{ let i = words1(iota(0)); stj_u64(v125, v139, |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
				v143 = iee5ec6016a56228a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, v135, v137, v141, add64(v23, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v125, v143, |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v145 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, a1, a2);
				v147 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
				v148 = and_r(v125, v147);
				v149 = any(&v148);
				if v149 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v148, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v148, splat(5u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v154 = v50;
						v155 = and_r(v148, v154);
						v156 = any(&v155);
						if v156 {
							v164 = lt64(v58, splat64(65536u64 as u64));
							v165 = bic_r(v155, v164);
							{ let i = words1(iota(0)); stj_u64(v155, bsl_w(v165, splat64(65536u64 as u64), v58), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v155, splat(7u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v171 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v148, orr_r(v171, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v174 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v148, v174, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v148, 48);
					v177 = orr_r(v124, v148);
					v159 = v177;
					break 'b18;
				} else {
					v159 = v124;
					break 'b18;
				}
			}
			v160 = bic_r(v125, v159);
			v161 = any(&v160);
			if v161 {
				'b26: {
					v179 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 48);
					v180 = fla(cx.fp as u64 + 13568, 4);
					v181 = ibe18cd6280ab1334(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v160, a0, a1, a2, v135, v39, v179, v180);
					v182 = v50;
					v183 = bic_r(v160, v182);
					{ let i = words1(iota(0)); stj_u64(v160, bsl_w(v183, v181, v58), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13568)) as *const u32).add(8 * r))));
					{ let i = words1(iota(0)); stj_u32(v160, bsl_r(v183, v186, splat(7u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v189 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
					v191 = cne_r(v189, splat(0u32 as u32));
					v192 = and_r(v160, v191);
					v193 = any(&v192);
					if v193 {
						'b27: {
							v196 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
							v198 = lt64(splat64(65536u64 as u64), v196);
							v199 = and_r(v192, v198);
							v200 = any(&v199);
							if v200 {
								{ let i = words1(iota(0)); stj_u64(v199, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v214 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v192, orr_r(v214, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v203 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v160, v203, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v205 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
					v207 = cne_r(v205, splat(0u32 as u32));
					v208 = bic_r(v160, v207);
					v209 = any(&v208);
					if v209 {
						v218 = i5aab6049d0326581(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v208, a0, a1, a2, a3, v181);
						v219 = bsl_w(v208, v218, splat64(18446744073709551615u64 as u64));
						v222 = v219;
						break 'b30;
					} else {
						v222 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v224 = ne64(v222, splat64(18446744073709551615u64 as u64));
					v225 = and_r(v160, v224);
					v226 = any(&v225);
					if v226 {
						{ let i = words1(iota(0)); stj_u64(v225, v222, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v160, 48);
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
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0380e44ee468533(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i999fe25e255a797b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0cc95d0f38c1ac3(cx: Cx) {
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
	id6c5b46ad4959e0b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `fx_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0e9106bc339e06e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-3))));
				v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v9 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = i4a97e3440db9c17e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `scan_marked`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0f8c016edf85735(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v20 = bsl_r(v16, sub_r(a3, v12), a3);
			v23 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-1))))));
			v24 = and_r(v20, splat(1));
			v26 = add_r(v23, mul_r(splat(4u32 as u32), v24));
			v29 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v26), 1);
			v31 = ceq_r(v24, splat(1u32 as u32));
			v32 = bic_r(v16, v31);
			v33 = ceq_r(v29, splat(4294967295u32 as u32));
			v34 = and_r(v33, splat(1));
			v40 = bsl_r(v16, cne_r(bsl_r(v32, and_r(orr_r(v33, ceq_r(v29, splat(4294967294u32 as u32))), splat(1)), v34), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v43;
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0fda69dfeee4592(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_ranges`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1029895a3cc6c87(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v3: R<1>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: i64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v126: R<1>;
	v3 = k;
	v19 = (((a1 as u64)) as *const u64).read_unaligned();
	v21 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64 + 3584);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v22 as u64) as *mut u8, 288); }
	(v25, v26, v27, v28) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v40 = v22.wrapping_add(12u64);
				v42 = mul64(cat_w(v27, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v43 = add64(splat64(v40 as u64), v42);
				v44 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v25, v27), 4);
				v46 = cge_r(v26, v44);
				v47 = and_r(v25, v46);
				v48 = any(&v47);
				if v48 {
					v51 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v47, v27), 4);
					v52 = v22.wrapping_add(24u64);
					v54 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v47, v27), 4);
					v57 = bsl_r(v47, add_r(v28, mul_r(v51, v54)), v28);
					v58 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v47, v27), 4);
					v60 = bsl_r(v47, sub_r(v26, v58), v26);
					v62 = bsl_r(v47, add_r(v27, splat(1u32 as u32)), v27);
					(v25, v26, v27, v28) = (v47, v60, v62, v57);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v31 = v22.wrapping_add(24u64);
		v33 = mul64(cat_w(v27, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v34 = add64(splat64(v31 as u64), v33);
		v35 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v3, v27), 4);
		v37 = add_r(v28, mul_r(v26, v35));
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v65, v66, v67, v68) = (v3, splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v38 as u64));
		'l7: loop {
			'b12: {
				v69 = any(&v65);
				if v69 {
					v96 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v65, v27), 4);
					v98 = clt_r(v66, v96);
					v99 = and_r(v65, v98);
					v100 = any(&v99);
					if v100 {
						v105 = add_r(splat(v21 as u32), mul_r(splat(16u32 as u32), add_r(v37, v66)));
						v108 = ld_u64((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v99, v105), 1);
						v109 = add_r(v105, splat(8u32 as u32));
						v112 = ld_u64((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v99, v109), 1);
						v114 = lt64s(v108, v67);
						v115 = bic_r(v99, v114);
						v117 = bsl_w(v99, bsl_w(v115, v67, v108), v67);
						v119 = lt64s(v68, v112);
						v120 = bic_r(v99, v119);
						v122 = bsl_w(v99, bsl_w(v120, v68, v112), v68);
						if v100 {
							v126 = bsl_r(v99, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v99, v126, v117, v122);
							continue 'l7;
						} else {
							(v71, v72) = (v117, v122);
							break 'b12;
						}
					} else {
						(v71, v72) = (v67, v68);
						break 'b12;
					}
				} else {
					(v71, v72) = (v67, v68);
					break 'b12;
				}
			}
			v74 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v3, v27), 4);
			v75 = add_r(v74, splat(120u32 as u32));
			v78 = cat_w(and_r(v75, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v81 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v75), 1);
			v85 = lo::<1, 2>(add64(v78, mul64(sx64(v81), splat64((8i64 as i64) as u64))));
			v87 = add_r(v85, mul_r(splat(16u32 as u32), v26));
			{ let i = words1(v87); stj_u64(v3, v71, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v91 = add_r(v87, splat(8u32 as u32));
			{ let i = words1(v91); stj_u64(v3, v72, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	}
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia10c74cfee6fa4c7(cx: Cx) {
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
	i91276bd085fb11fd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ord_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia14575a2235004a9(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v66: R<1>;
	let mut v71: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v100: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v75: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = a4.wrapping_mul(16u32);
			v19 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v17 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v17 as u32));
			v21 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
			v23 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
			v26 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v23), 1);
			v28 = add_r(v19, sub_r(a5, v21));
			v31 = clt_r(sub_r(splat(a3 as u32), v19), splat(v17 as u32));
			v32 = bic_r(v0, v31);
			v34 = bsl_r(v32, add_r(v19, splat(v17 as u32)), splat(a3 as u32));
			(v40, v41, v42) = (v0, v19, v28);
			'l3: loop {
				v43 = any(&v40);
				if v43 {
					v46 = clt_r(v41, v34);
					v47 = and_r(v40, v46);
					v48 = any(&v47);
					if v48 {
						'b12: {
							v52 = ceq_r(v41, v21);
							v53 = and_r(v47, v52);
							v54 = bic_r(v47, v53);
							v55 = any(&v54);
							if v55 {
								v60 = clt_r(sub_r(v34, v41), splat(a4 as u32));
								v61 = bic_r(v54, v60);
								v63 = bsl_r(v61, add_r(v41, splat(a4 as u32)), v34);
								(v68, v69, v70) = (v54, v41, v63);
								'l11: loop {
									'b19: {
										v71 = any(&v68);
										if v71 {
											v78 = clt_r(v69, v70);
											v79 = and_r(v68, v78);
											v80 = any(&v79);
											if v80 {
												v84 = R(core::array::from_fn(|r| vshlq_u32(add_r(v69, v70).0[r], vdupq_n_s32(-1))));
												v86 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v84));
												v89 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v79, v86), 1);
												v90 = i3502769e8a05b7bb(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v79, a0, v89, v26);
												v91 = v90;
												v92 = and_r(v79, v91);
												v93 = bic_r(v79, v91);
												v95 = bsl_r(v92, add_r(v84, splat(1u32 as u32)), v69);
												v96 = bsl_r(v93, v84, v70);
												(v68, v69, v70) = (v79, v95, v96);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v75 = bsl_r(v54, add_r(v42, sub_r(v69, v41)), v42);
									v66 = v75;
									break 'b12;
								}
							} else {
								v66 = v42;
								break 'b12;
							}
						}
						if v48 {
							v100 = bsl_r(v47, add_r(v41, splat(a4 as u32)), v41);
							(v40, v41, v42) = (v47, v100, v66);
							continue 'l3;
						} else {
							v38 = v66;
							break 'b4;
						}
					} else {
						v38 = v42;
						break 'b4;
					}
				} else {
					v38 = v42;
					break 'b4;
				}
			}
		} else {
			v36 = icc4816e98ff61e41(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2, a3, a4, a5);
			v38 = v36;
			break 'b4;
		}
	}
	return v38;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia16708af82e6b57d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i120b49af7678f137(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `plan_lines_fold_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1be424bded6300c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v137: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 44544);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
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
			v113 = (((v70.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			if ((v113 != 0u64)) {
				v118 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v118);
				ie4c7ba4503e0cbdd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, splat64(v119 as u64), add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v81)));
				return ;
			} else {
				if v101 {
					'b17: {
						v125 = fla(cx.fp as u64 + 19968, 216);
						v127 = splat(if ((v70 == v70)) { u32::MAX } else { 0 });
						v128 = bic_r(v100, v127);
						v129 = any(&v128);
						if v129 {
							i761b0d7c2d597781(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, splat64(v53 as u64), splat64(v70 as u64));
							v133 = fla(cx.fp as u64 + 43008, 216);
							cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 43008), iota(0), 216), &v100, 216);
							break 'b17;
						} else {
							i439f7f5c4d1b642a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v70);
							v137 = (cx.fp as u64 + 43008);
							cpy(at((cx.fp as u64 + 19968), iota(0), 216), [(v137 as u64); 8], &v100, 216);
							break 'b17;
						}
					}
					v141 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v141);
					v144 = (((v67.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v144);
					v147 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v147);
					i3474f8a93d843663(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v125, splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), v81);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2297970bcfefb32(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v37: R<1>;
	let mut v40: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v71: R<1>;
	let mut v78: u32;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v87: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v95: R<1>;
	let mut v99: R<1>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 2304, 4);
			{ let i = words1(iota(0)); stj_u32(v30, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v39 = v30;
			'l3: loop {
				'b9: {
					v40 = any(&v39);
					if v40 {
						v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
						v57 = clt_r(v55, splat(v25 as u32));
						v58 = and_r(v39, v57);
						v59 = any(&v58);
						if v59 {
							v62 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
							v63 = add_r(v26, v62);
							{ let i = words1(v63); stj_u64(v58, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v67 = bic_r(v58, v29);
							v68 = any(&v67);
							if v68 {
								v71 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
								{ let i = words1(iota(0)); stj_u32(v67, add_r(v71, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v39 = v67;
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b14: {
					v42 = add_r(v26, splat(0u32 as u32));
					{ let i = words1(v42); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v46 = add_r(v26, splat(208u32 as u32));
					{ let i = words1(v46); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v52 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
					v53 = (a5 == 4294967295u32);
					if v53 {
						v78 = 0u32;
						break 'b14;
					} else {
						v78 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words1(v26); stj_u16(v30, splat(((v78 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v81 = add_r(v26, splat(32u32 as u32));
					v83 = add64(splat64(a0 as u64), cat_w(v81, R([vdupq_n_u32(0); 1])));
					if v53 {
						v87 = 0u32;
						break 'b17;
					} else {
						v87 = 1u32;
						break 'b17;
					}
				}
				{ let i = words1(v81); stj_u32(v30, splat(v87 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v89 = add_r(v26, splat(40u32 as u32));
				v90 = add_r(v26, splat(256u32 as u32));
				v91 = i4c72cdd3d56186bc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i618fc63274832862(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v89, v90, a3, a4, v91);
				zro(at((cx.fp as u64 + 2304), iota(0), 4), &v30, 4);
				{ let i = words1(iota(0)); stj_u32(v30, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v95 = add_r(v26, splat(72u32 as u32));
				if925a1092943314a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v95, add_r(v90, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v99 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v99;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia25600a43e168430(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v159: u32;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v197: u32;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<1>;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla(cx.fp as u64 + 27904, 216);
									v149 = fla(cx.fp as u64 + 34816, 216);
									v150 = (l64(v146)[first(&v115)] as u64);
									v152 = eq64(v146, splat64(v150 as u64));
									v153 = bic_r(v115, v152);
									v154 = any(&v153);
									if v154 {
										i2330934dfd4f2c9c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, true);
										v163 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									} else {
										if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v150, v142, v145, true);
										v167 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									}
								}
								'b35: {
									cpy(at((cx.fp as u64 + 27904), iota(0), 216), at((cx.fp as u64 + 34816), iota(0), 216), &v115, 216);
									v171 = fla(cx.fp as u64 + 41728, 64);
									v172 = v142.wrapping_add(4u64);
									v173 = (((v172 as u64)) as *const u32).read_unaligned();
									v174 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v173 as u32));
									v175 = fla(cx.fp as u64 + 28116, 216);
									v176 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
									v177 = fla(cx.fp as u64 + 43776, 64);
									v178 = (l64(v174)[first(&v115)] as u64);
									v180 = eq64(v174, splat64(v178 as u64));
									v181 = bic_r(v115, v180);
									v182 = any(&v181);
									if v182 {
										iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v174, v176);
										v185 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									} else {
										i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v178, v176);
										v189 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									}
								}
								cpy(at((cx.fp as u64 + 41728), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v115, 64);
								v193 = (((v172 as u64)) as *const u32).read_unaligned();
								v194 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v193 as u32));
								v195 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
								v157 = v195;
								break 'b27;
							} else {
								v157 = splat(v44 as u32);
								break 'b27;
							}
						}
						v159 = (words1(bsl_r(v137, splat(0u32 as u32), v157))[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v159);
						if v62 {
							v197 = v85.wrapping_add(1u32);
							if v62 {
								if ((v197 < v47)) {
									v85 = v197;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2be350f05321bf5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v123: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = fla(cx.fp as u64 + 10240, 248);
				i4a93b96dbfff435d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, a2);
				v38 = fla(cx.fp as u64 + 36352, 248);
				cpy(at((cx.fp as u64 + 10240), iota(0), 248), at((cx.fp as u64 + 36352), iota(0), 248), &v15, 248);
				v40 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v40)[last(&v15)] as u32));
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (splat(0u32 as u32), 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned((l64(cat_w(v72, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = (words1(add_r(v72, splat(v73 as u32)))[first(&v15)] as u32);
				v108 = i3ec7e5a6510c2032(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29, v107);
				v111 = v108;
				break 'b11;
			} else {
				v111 = splat(0u32 as u32);
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned((l64(cat_w(v111, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			v114 = a3.wrapping_add(368u64);
			v116 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v118 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v116 < v118)) {
				v123 = v116;
				break 'b14;
			} else {
				v123 = v118;
				break 'b14;
			}
		}
		(((v114 as u64)) as *mut u64).write_unaligned(((v123 as u64)));
		return ;
	}
}

