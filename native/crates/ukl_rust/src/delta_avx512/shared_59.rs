//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib76186119d02073f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
	let mut v7: R<1>;
	let mut v21: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v46: R<2>;
	let mut v50: u32;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v56: R<1>;
	let mut v62: bool;
	let mut v81: bool;
	let mut v64: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v102: bool;
	let mut v636: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v643: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v647: u64;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v273: R<1>;
	let mut v660: R<2>;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v255: R<1>;
	let mut v294: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v296: R<1>;
	let mut v669: u32;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v346: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v223: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v337: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v594: R<2>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v595: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v551: R<1>;
	let mut v600: R<2>;
	let mut v601: R<1>;
	let mut v604: R<1>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v620: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: u64;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v632: R<1>;
	let mut v438: R<2>;
	let mut v442: R<2>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v486: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v496: R<1>;
	let mut v487: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v498: R<1>;
	let mut v525: R<1>;
	'b4: {
		v7 = k;
		v21 = R([vdupq_n_u32(0); 1]);
		v34 = false;
		v36 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v37 = add64(a1, splat64(52u64 as u64));
		v38 = lda_u32(v37, v7);
		v40 = ceq_r(v38, splat(64u32 as u32));
		v41 = bic_r(v7, v40);
		v42 = lda_u32(v37, v41);
		v46 = bsl_w(v41, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v50 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), splat(v50 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
				v56 = add_r(v36, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v56, splat(4u32.wrapping_mul(v50) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
				v62 = any(&v7);
				if v62 {
					v64 = v50.wrapping_add(1u32);
					if v62 {
						if ((v64 < 64u32)) {
							v50 = v64;
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v81 = any(&v72);
			if v81 {
				v87 = ne64(v73, v46);
				v88 = and_r(v72, v87);
				v89 = any(&v88);
				if v89 {
					(v94, v95, v96, v97, v98, v99, v100, v101) = (v88, splat(0u32 as u32), v73, v74, v75, v76, v77, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v102 = any(&v94);
							if v102 {
								v113 = lda_u32(v37, v94);
								v115 = clt_r(v95, v113);
								v116 = and_r(v94, v115);
								v117 = any(&v116);
								if v117 {
									'b37: {
										v120 = cat_w(v95, R([vdupq_n_u32(0); 1]));
										v124 = ne64(and_r(shrv64(v96, and_r(lo::<1, 2>(v120), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v125 = and_r(v116, v124);
										v126 = bic_r(v116, v125);
										v127 = bic_r(v126, v97);
										v128 = any(&v127);
										if v128 {
											'b43: {
												v131 = fla((cx.fp as u64).wrapping_add(13056), 4);
												v132 = i3c395e431eb7a8ad(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v127, a0, a1, v95, v96, v131);
												v133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13056)) as *const u32).add(16 * r))));
												v134 = ceq_r(v133, splat(0u32 as u32));
												v135 = v134;
												v136 = bic_r(v127, v135);
												v137 = any(&v136);
												if v137 {
													v149 = i6deb1044de5722fb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v136, a0, a1, v95, v96);
													v151 = bsl_r(v136, ceq_r(v149, R([vdupq_n_u32(0); 1])), v134);
													v154 = v151;
													break 'b43;
												} else {
													v154 = v134;
													break 'b43;
												}
											}
											v155 = v154;
											v156 = and_r(v127, v155);
											v157 = orr_r(v125, v156);
											v158 = bic_r(v127, v157);
											v159 = bic_r(v158, v97);
											v160 = any(&v159);
											if v160 {
												'b61: {
													v162 = fla((cx.fp as u64).wrapping_add(13312), 48);
													v163 = fla((cx.fp as u64).wrapping_add(14848), 48);
													v164 = (l64(a0)[first(&v159) & 15] as u64);
													v166 = eq64(a0, splat64(v164 as u64));
													v167 = bic_r(v159, v166);
													v168 = (l64(a1)[first(&v159) & 15] as u64);
													v170 = eq64(a1, splat64(v168 as u64));
													v171 = bic_r(v159, v170);
													v172 = orr_r(v167, v171);
													v173 = any(&v172);
													if v173 {
														i564aafb31f06480a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, a0, a1, v95, v96);
														v177 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													} else {
														i6ad6496e788f32d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, v164, v168, v95, v96);
														v181 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(14848), &v159, 48);
												v185 = fla((cx.fp as u64).wrapping_add(13356), 48);
												v186 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
												v188 = ceq_r(v186, splat(0u32 as u32));
												v189 = and_r(v159, v188);
												v190 = bsl_r(v189, splat(if false { u32::MAX } else { 0 }), v98);
												v191 = orr_r(v97, v189);
												v192 = bic_r(v159, v157);
												v193 = bic_r(v192, v191);
												v194 = any(&v193);
												if v194 {
													'b79: {
														v196 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v193, v162, v99, v100);
														v197 = bsl_w(v193, v196, v99);
														v198 = fla((cx.fp as u64).wrapping_add(13320), 48);
														v199 = ld_u64(((cx.fp as u64).wrapping_add(13320)) as *const u8, iota(0), 48);
														v200 = ge64(splat64(4294967295u64 as u64), v100);
														v203 = and_r(v200, ge64(splat64(4294967295u64 as u64), v199));
														v204 = and_r(v193, v203);
														v206 = shr64(mul64(v100, v199), (16u64 as u32) % 64);
														v207 = bic_r(v193, v157);
														v208 = bic_r(v207, v204);
														v209 = any(&v208);
														if v209 {
															v213 = ge64(v100, v199);
															v214 = bic_r(v208, v213);
															v215 = bsl_w(v214, v199, v100);
															v216 = bsl_w(v214, v100, v199);
															v218 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v208, shr64(v215, (16u64 as u32) % 64), v216);
															v219 = bsl_w(v208, v218, v206);
															v222 = v219;
															break 'b79;
														} else {
															v222 = v206;
															break 'b79;
														}
													}
													'b92: {
														v223 = bsl_w(v193, v222, v100);
														if a7 {
															v228 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v95), R([vdupq_n_u32(0); 1])));
															v229 = fla((cx.fp as u64).wrapping_add(13352), 48);
															v230 = ld_u32(((cx.fp as u64).wrapping_add(13352)) as *const u8, iota(0), 48);
															sta_u8(v228, v193, and_r(v230, splat(0xff)));
															v233 = add_r(v36, splat(152u32 as u32));
															v237 = add64(a6, cat_w(add_r(v233, mul_r(splat(4u32 as u32), v95)), R([vdupq_n_u32(0); 1])));
															v238 = fla((cx.fp as u64).wrapping_add(13336), 48);
															v239 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															v241 = lt64(splat64(4294967295u64 as u64), v239);
															v242 = bic_r(v193, v241);
															v243 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															sta_u32(v237, v193, bsl_r(v242, (lo::<1, 2>(v243)), splat(4294967295u32 as u32)));
															break 'b92;
														} else {
															break 'b92;
														}
													}
													v251 = bsl_w(v193, orr_r(v96, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v120), splat(63)))), v96);
													v252 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v101);
													(v140, v141, v142, v143, v144, v145) = (v191, v251, v190, v197, v223, v252);
													break 'b37;
												} else {
													(v140, v141, v142, v143, v144, v145) = (v191, v96, v190, v99, v100, v101);
													break 'b37;
												}
											} else {
												(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
												break 'b37;
											}
										} else {
											(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
											break 'b37;
										}
									}
									v146 = bic_r(v116, v140);
									v147 = any(&v146);
									if v147 {
										v255 = bsl_r(v146, add_r(v95, splat(1u32 as u32)), v95);
										(v94, v95, v96, v97, v98, v99, v100, v101) = (v146, v255, v141, v140, v142, v143, v144, v145);
										continue 'l16;
									} else {
										(v104, v105, v106, v107, v108, v109) = (v140, v145, v141, v142, v143, v144);
										break 'b26;
									}
								} else {
									(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
									break 'b26;
								}
							} else {
								(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
								break 'b26;
							}
						}
						'b40: {
							v110 = bic_r(v88, v104);
							v111 = any(&v110);
							if v111 {
								v258 = v105;
								v259 = and_r(v110, v258);
								v260 = bic_r(v110, v259);
								v261 = bic_r(v260, v104);
								v262 = any(&v261);
								if v262 {
									v275 = fla((cx.fp as u64).wrapping_add(13056), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v277 = fla((cx.fp as u64).wrapping_add(13064), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v279 = fla((cx.fp as u64).wrapping_add(13072), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v281 = fla((cx.fp as u64).wrapping_add(13080), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v283 = fla((cx.fp as u64).wrapping_add(13088), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v285 = fla((cx.fp as u64).wrapping_add(13096), 48);
									{ let i = words1(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v287 = fla((cx.fp as u64).wrapping_add(13100), 48);
									{ let i = words1(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v291, v292, v293) = (v261, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v294 = any(&v291);
											if v294 {
												v298 = lda_u32(v37, v291);
												v299 = clt_r(v292, v298);
												v302 = and_r(v299, ceq_r(v293, R([vdupq_n_u32(0); 1])));
												v303 = and_r(v291, v302);
												v304 = any(&v303);
												if v304 {
													'b69: {
														v310 = eq64(and_r(shrv64(v106, and_r(lo::<1, 2>(cat_w(v292, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v311 = v310;
														v312 = and_r(v303, v311);
														v313 = any(&v312);
														if v313 {
															v316 = i675b77675084cc9d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v312, a0, a1, v292);
															v317 = bsl_r(v312, v316, v310);
															v320 = v317;
															break 'b69;
														} else {
															v320 = v310;
															break 'b69;
														}
													}
													'b80: {
														v321 = v320;
														v322 = and_r(v303, v321);
														v323 = any(&v322);
														if v323 {
															v325 = i6deb1044de5722fb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v322, a0, a1, v292, v106);
															v326 = bsl_r(v322, v325, v320);
															v329 = v326;
															break 'b80;
														} else {
															v329 = v320;
															break 'b80;
														}
													}
													v330 = v329;
													v331 = and_r(v303, v330);
													v332 = bsl_r(v331, splat(if true { u32::MAX } else { 0 }), v293);
													v333 = bic_r(v303, v104);
													v334 = any(&v333);
													if v334 {
														v337 = bsl_r(v333, add_r(v292, splat(1u32 as u32)), v292);
														(v291, v292, v293) = (v333, v337, v332);
														continue 'l46;
													} else {
														v296 = v332;
														break 'b58;
													}
												} else {
													v296 = v293;
													break 'b58;
												}
											} else {
												v296 = v293;
												break 'b58;
											}
										}
										(v340, v341, v342, v343, v344, v345) = (v261, splat(0u32 as u32), v104, v107, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
										'l64: loop {
											'b78: {
												v346 = any(&v340);
												if v346 {
													v356 = clt_r(v341, splat(64u32 as u32));
													v357 = and_r(v340, v356);
													v358 = any(&v357);
													if v358 {
														'b89: {
															v362 = ceq_r(a3, splat(2u32 as u32));
															v363 = and_r(v357, v362);
															v364 = bic_r(v357, v362);
															v366 = lda_u64(add64(a1, splat64(16u64 as u64)), v363);
															v371 = lda_u8(add64(v366, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v341), R([vdupq_n_u32(0); 1]))), v363);
															v373 = bsl_r(v364, v341, v371);
															v374 = lda_u32(v37, v357);
															v375 = cge_r(v373, v374);
															v380 = orr_r(v375, ne64(and_r(shrv64(v106, and_r(lo::<1, 2>(cat_w(v373, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v381 = v380;
															v382 = bic_r(v357, v381);
															v383 = any(&v382);
															if v383 {
																v386 = i675b77675084cc9d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v382, a0, a1, v373);
																v388 = bsl_r(v382, ceq_r(v386, R([vdupq_n_u32(0); 1])), v380);
																v391 = v388;
																break 'b89;
															} else {
																v391 = v380;
																break 'b89;
															}
														}
														'b99: {
															v392 = v391;
															v393 = and_r(v357, v392);
															v394 = bic_r(v357, v393);
															v395 = bic_r(v394, v342);
															v396 = any(&v395);
															if v396 {
																'b101: {
																	v398 = v296;
																	v399 = and_r(v395, v398);
																	v400 = any(&v399);
																	if v400 {
																		v410 = i6deb1044de5722fb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v399, a0, a1, v373, v106);
																		v412 = bsl_r(v399, ceq_r(v410, R([vdupq_n_u32(0); 1])), v296);
																		v415 = v412;
																		break 'b101;
																	} else {
																		v415 = v296;
																		break 'b101;
																	}
																}
																v416 = v415;
																v417 = and_r(v395, v416);
																v418 = orr_r(v393, v417);
																v419 = bic_r(v395, v418);
																v420 = bic_r(v419, v342);
																v421 = any(&v420);
																if v421 {
																	'b111: {
																		v423 = fla((cx.fp as u64).wrapping_add(15616), 48);
																		v424 = fla((cx.fp as u64).wrapping_add(17152), 48);
																		v425 = (l64(a0)[first(&v420) & 15] as u64);
																		v427 = eq64(a0, splat64(v425 as u64));
																		v428 = bic_r(v420, v427);
																		v429 = (l64(a1)[first(&v420) & 15] as u64);
																		v431 = eq64(a1, splat64(v429 as u64));
																		v432 = bic_r(v420, v431);
																		v433 = orr_r(v428, v432);
																		v434 = any(&v433);
																		if v434 {
																			i564aafb31f06480a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, a0, a1, v373, v106);
																			v438 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		} else {
																			i6ad6496e788f32d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, v425, v429, v373, v106);
																			v442 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(17152), &v420, 48);
																	v446 = fla((cx.fp as u64).wrapping_add(15660), 48);
																	v447 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																	v449 = ceq_r(v447, splat(0u32 as u32));
																	v450 = and_r(v420, v449);
																	v451 = bsl_r(v450, splat(if false { u32::MAX } else { 0 }), v343);
																	v452 = orr_r(v342, v450);
																	v453 = bic_r(v420, v418);
																	v454 = bic_r(v453, v452);
																	v455 = any(&v454);
																	if v455 {
																		'b118: {
																			v457 = fla((cx.fp as u64).wrapping_add(18688), 4);
																			v458 = i3c395e431eb7a8ad(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v454, a0, a1, v373, v106, v457);
																			v459 = cne_r(v458, splat(0u32 as u32));
																			v460 = and_r(v459, splat(1));
																			v462 = ceq_r(v344, splat(4294967295u32 as u32));
																			v463 = bic_r(v454, v462);
																			v464 = any(&v463);
																			if v464 {
																				'b121: {
																					v468 = cne_r(a3, splat(1u32 as u32));
																					v469 = bic_r(v463, v468);
																					v470 = any(&v469);
																					if v470 {
																						'b126: {
																							v480 = and_r(v459, ceq_r(v345, R([vdupq_n_u32(0); 1])));
																							v481 = v480;
																							v482 = bic_r(v469, v481);
																							v483 = any(&v482);
																							if v483 {
																								'b127: {
																									v490 = ceq_r(v460, and_r(v345, splat(1)));
																									v491 = v490;
																									v492 = and_r(v482, v491);
																									v493 = any(&v492);
																									if v493 {
																										v500 = fla((cx.fp as u64).wrapping_add(19968), 48);
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(15616), &v492, 48);
																										v502 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v503 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v502, 65536u64);
																										v504 = fla((cx.fp as u64).wrapping_add(19976), 48);
																										v505 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v506 = add64(v503, v505);
																										v508 = lt64(v506, v503);
																										v509 = bic_r(v492, v508);
																										v510 = bsl_w(v509, v506, splat64(18446744073709551615u64 as u64));
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(13056), &v492, 48);
																										v512 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v513 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v512, 65536u64);
																										v514 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v515 = add64(v513, v514);
																										v517 = lt64(v515, v513);
																										v518 = bic_r(v492, v517);
																										v521 = bsl_r(v492, lt64(v510, bsl_w(v518, v515, splat64(18446744073709551615u64 as u64))), v490);
																										v524 = v521;
																										break 'b127;
																									} else {
																										v524 = v490;
																										break 'b127;
																									}
																								}
																								v525 = bsl_r(v482, v524, v480);
																								v496 = v525;
																								break 'b126;
																							} else {
																								v496 = v480;
																								break 'b126;
																							}
																						}
																						v498 = bsl_r(v469, and_r(v496, splat(1)), splat((0i64 as i32) as u32));
																						v486 = v498;
																						break 'b121;
																					} else {
																						v486 = splat((0i64 as i32) as u32);
																						break 'b121;
																					}
																				}
																				v487 = bsl_r(v463, v486, splat((1i64 as i32) as u32));
																				v473 = v487;
																				break 'b118;
																			} else {
																				v473 = splat((1i64 as i32) as u32);
																				break 'b118;
																			}
																		}
																		v475 = cne_r(v473, R([vdupq_n_u32(0); 1]));
																		v476 = and_r(v454, v475);
																		v477 = any(&v476);
																		if v477 {
																			v527 = bsl_r(v476, v373, v344);
																			v528 = ld_u64(((cx.fp as u64).wrapping_add(15616)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v528, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v530 = fla((cx.fp as u64).wrapping_add(15624), 48);
																			v531 = ld_u64(((cx.fp as u64).wrapping_add(15624)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v531, |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v533 = fla((cx.fp as u64).wrapping_add(15632), 48);
																			v534 = ld_u64(((cx.fp as u64).wrapping_add(15632)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v534, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v536 = fla((cx.fp as u64).wrapping_add(15640), 48);
																			v537 = ld_u64(((cx.fp as u64).wrapping_add(15640)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v537, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v539 = fla((cx.fp as u64).wrapping_add(15648), 48);
																			v540 = ld_u64(((cx.fp as u64).wrapping_add(15648)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v540, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v542 = fla((cx.fp as u64).wrapping_add(15656), 48);
																			v543 = ld_u32(((cx.fp as u64).wrapping_add(15656)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v476, v543, |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v545 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v476, v545, |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v547 = bsl_r(v476, v459, v345);
																			(v403, v404, v405, v406) = (v452, v451, v527, v547);
																			break 'b99;
																		} else {
																			(v403, v404, v405, v406) = (v452, v451, v344, v345);
																			break 'b99;
																		}
																	} else {
																		(v403, v404, v405, v406) = (v452, v451, v344, v345);
																		break 'b99;
																	}
																} else {
																	(v403, v404, v405, v406) = (v342, v343, v344, v345);
																	break 'b99;
																}
															} else {
																(v403, v404, v405, v406) = (v342, v343, v344, v345);
																break 'b99;
															}
														}
														v407 = bic_r(v357, v403);
														v408 = any(&v407);
														if v408 {
															v551 = bsl_r(v407, add_r(v341, splat(1u32 as u32)), v341);
															(v340, v341, v342, v343, v344, v345) = (v407, v551, v403, v404, v405, v406);
															continue 'l64;
														} else {
															(v348, v349, v350, v351) = (v403, v405, v404, v406);
															break 'b78;
														}
													} else {
														(v348, v349, v350, v351) = (v342, v344, v343, v345);
														break 'b78;
													}
												} else {
													(v348, v349, v350, v351) = (v342, v344, v343, v345);
													break 'b78;
												}
											}
											v352 = bic_r(v261, v348);
											v353 = any(&v352);
											if v353 {
												v555 = ceq_r(v349, splat(4294967295u32 as u32));
												v556 = and_r(v352, v555);
												v557 = bsl_r(v556, splat(if false { u32::MAX } else { 0 }), v350);
												v558 = orr_r(v348, v556);
												v559 = bic_r(v352, v259);
												v560 = bic_r(v559, v558);
												v561 = any(&v560);
												if v561 {
													'b100: {
														v565 = ceq_r(v351, R([vdupq_n_u32(0); 1]));
														v566 = and_r(v560, v565);
														v568 = bsl_r(v566, add_r(v78, splat(1u32 as u32)), v78);
														v569 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v560, v275, v108, v109);
														v570 = bsl_w(v560, v569, v108);
														v571 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 48);
														v572 = ge64(splat64(4294967295u64 as u64), v109);
														v575 = and_r(v572, ge64(splat64(4294967295u64 as u64), v571));
														v576 = and_r(v560, v575);
														v578 = shr64(mul64(v109, v571), (16u64 as u32) % 64);
														v579 = bic_r(v560, v259);
														v580 = bic_r(v579, v576);
														v581 = any(&v580);
														if v581 {
															v585 = ge64(v109, v571);
															v586 = bic_r(v580, v585);
															v587 = bsl_w(v586, v571, v109);
															v588 = bsl_w(v586, v109, v571);
															v590 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v580, shr64(v587, (16u64 as u32) % 64), v588);
															v591 = bsl_w(v580, v590, v578);
															v594 = v591;
															break 'b100;
														} else {
															v594 = v578;
															break 'b100;
														}
													}
													'b108: {
														v595 = bsl_w(v560, v594, v109);
														if a7 {
															v600 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v349), R([vdupq_n_u32(0); 1])));
															v601 = ld_u32(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 48);
															sta_u8(v600, v560, and_r(v601, splat(0xff)));
															v604 = add_r(v36, splat(152u32 as u32));
															v608 = add64(a6, cat_w(add_r(v604, mul_r(splat(4u32 as u32), v349)), R([vdupq_n_u32(0); 1])));
															v609 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															v611 = lt64(splat64(4294967295u64 as u64), v609);
															v612 = bic_r(v560, v611);
															v613 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															sta_u32(v608, v560, bsl_r(v612, (lo::<1, 2>(v613)), splat(4294967295u32 as u32)));
															v620 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v79), R([vdupq_n_u32(0); 1])));
															sta_u8(v620, v560, and_r(v349, splat(0xff)));
															break 'b108;
														} else {
															break 'b108;
														}
													}
													v626 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v349, R([vdupq_n_u32(0); 1]))), splat(63)));
													v628 = bsl_w(v560, orr_r(v80, v626), v80);
													v630 = bsl_w(v560, orr_r(v106, v626), v106);
													v632 = bsl_r(v560, add_r(v79, splat(1u32 as u32)), v79);
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v630, v557, v570, v595, v568, v632, v628);
													break 'b40;
												} else {
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v106, v557, v108, v109, v78, v79, v80);
													break 'b40;
												}
											} else {
												(v265, v266, v267, v268, v269, v270, v271, v272) = (v348, v106, v350, v108, v109, v78, v79, v80);
												break 'b40;
											}
										}
									}
								} else {
									(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
									break 'b40;
								}
							} else {
								(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
								break 'b40;
							}
						}
						v273 = bic_r(v88, v265);
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v273, v266, v265, v267, v268, v269, v270, v271, v272);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v83 = bic_r(v7, v74);
			v84 = any(&v83);
			if v84 {
				'b29: {
					if a7 {
						if v84 {
							(v645, v646) = (0u32, v79);
							'l34: loop {
								'b47: {
									v647 = (v645 as u64);
									v651 = eq64(and_r(shr64(v80, (v647 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v652 = and_r(v83, v651);
									v653 = any(&v652);
									if v653 {
										v660 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v646), R([vdupq_n_u32(0); 1])));
										sta_u8(v660, v652, splat(((v645 as u8)) as u32));
										v664 = bsl_r(v652, add_r(v646, splat(1u32 as u32)), v646);
										v667 = v664;
										break 'b47;
									} else {
										v667 = v646;
										break 'b47;
									}
								}
								if v84 {
									v669 = v645.wrapping_add(1u32);
									if v84 {
										if ((v669 < 64u32)) {
											(v645, v646) = (v669, v667);
											continue 'l34;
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
					} else {
						break 'b29;
					}
				}
				sta_u64(a4, v83, v76);
				sta_u32(a5, v83, v78);
				sta_u32(a8, v83, v79);
				v643 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v75);
				v636 = v643;
				break 'b23;
			} else {
				v636 = v75;
				break 'b23;
			}
		}
		return v636;
	}
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib78edb49cabac713(cx: Cx) {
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
	i87d27d4434f68d1f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7aec40483f406e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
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
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_sj`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7bb0e65db1c5a84(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v12 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
				v13 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v12, a1);
				v14 = fla((cx.fp as u64).wrapping_add(14080), 80);
				if v9 {
					i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
					v21 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				} else {
					ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v5, v13);
					v25 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				}
			}
			v28 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v14, a1, splat(3u32 as u32));
			v18 = v28;
			break 'b5;
		} else {
			v16 = i055e93681bcf1934(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `change_rows_change_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7ea7b40eeb46064(cx: Cx) {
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
	ibc725462486f9480(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7eaba68f51a9803(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v11 = (l64(a0)[first(&v3) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = (l64(a3)[first(&v3) & 15] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ifc5c03f7b07d49f5(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
			v24 = ceq_r(v22, R([vdupq_n_u32(0); 1]));
			v25 = and_r(v3, v24);
			v26 = bic_r(v3, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = add64(a3, splat64(60u64 as u64));
					v34 = lda_u32(v33, v26);
					v36 = ceq_r(v34, splat(4294967295u32 as u32));
					v37 = bic_r(v26, v36);
					v38 = any(&v37);
					if v38 {
						v41 = lda_u32(v33, v37);
						v42 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, a3, a4, v41);
						v43 = bsl_w(v37, v42, splat64((0i64 as i64) as u64));
						v46 = v43;
						break 'b8;
					} else {
						v46 = splat64((0i64 as i64) as u64);
						break 'b8;
					}
				}
				(v48, v49, v50, v51) = (v26, a1, splat(if false { u32::MAX } else { 0 }), v25);
				'l9: loop {
					'b14: {
						v52 = any(&v48);
						if v52 {
							v58 = cne_r(v49, a2);
							v59 = and_r(v48, v58);
							v60 = any(&v59);
							if v60 {
								'b17: {
									v63 = fla((cx.fp as u64).wrapping_add(9472), 80);
									v64 = fla((cx.fp as u64).wrapping_add(12032), 80);
									v65 = (l64(a0)[first(&v59) & 15] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v59, v67);
									v69 = any(&v68);
									if v69 {
										i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, a0, v49);
										v73 = fla((cx.fp as u64).wrapping_add(24064), 80);
										cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v59, 80);
										break 'b17;
									} else {
										ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, v65, v49);
										v77 = fla((cx.fp as u64).wrapping_add(24064), 80);
										cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v59, 80);
										break 'b17;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v59, 80);
								v81 = i4cf394ea38a40bf1(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, v63, a3, v46, a4);
								v82 = v81;
								v83 = and_r(v59, v82);
								v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v50);
								v85 = orr_r(v51, v83);
								v86 = bic_r(v59, v85);
								v87 = fla((cx.fp as u64).wrapping_add(9524), 80);
								v88 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
								v89 = bsl_r(v86, v88, v49);
								(v48, v49, v50, v51) = (v86, v89, v84, v85);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
					v54 = bic_r(v26, v51);
					v55 = bsl_r(v54, splat(if true { u32::MAX } else { 0 }), v50);
					v31 = v55;
					break 'b5;
				}
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = ib5fd8516d2ddd279(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2, v15, a4);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib81505ba0b76dc00(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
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
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib82ce47e77774709(cx: Cx, k: R<1>, a0: u64, a1: i64) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i45dde5e2efd079c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, splat64(a1 as u64)), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8523c185363bd33(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	'b3: {
		v0 = k;
		v20 = (((a1 as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v20 == 0u32)) {
			v44 = i9f78d63eec066afc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, add_r(splat(v22 as u32), a2), v24);
			v48 = v44;
			break 'b3;
		} else {
			if ((v20 == 1u32)) {
				v54 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), add_r(splat(v32.wrapping_add(v26).wrapping_mul(v34) as u32), a2)));
				v57 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v54), 1);
				v58 = bsl_r(v0, { let w0 = words1(v57); let w1 = words1(splat(v34 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
				v59 = ic3ac659b6b6397f6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v36, v26);
				v60 = i9f78d63eec066afc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v58, v59);
				v48 = v60;
				break 'b3;
			} else {
				if ((v20 == 2u32)) {
					v68 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), add_r(splat(v32.wrapping_add(v26).wrapping_mul(v34) as u32), a2)));
					v71 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v68), 1);
					v73 = cat_w(bsl_r(v0, { let w0 = words1(v71); let w1 = words1(splat(v34 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1]));
					v48 = v73;
					break 'b3;
				} else {
					if ((v20 == 3u32)) {
						v80 = add_r(splat(v38 as u32), mul_r(splat(8u32 as u32), add_r(splat(v26.wrapping_mul(v34) as u32), a2)));
						v83 = ld_u64((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v80), 1);
						v48 = v83;
						break 'b3;
					} else {
						v89 = add_r(splat(v40 as u32), mul_r(splat(4u32 as u32), add_r(splat(v26.wrapping_mul(v34.wrapping_add(1u32)) as u32), a2)));
						v92 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v89), 1);
						v93 = cat_w(v92, R([vdupq_n_u32(0); 1]));
						v48 = v93;
						break 'b3;
					}
				}
			}
		}
	}
	return v48;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib868ebbd2fc09bed(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v75: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1) & 15] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v1) & 15] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a4)[first(&v1) & 15] as u64);
		v32 = eq64(a4, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v38 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
			v40 = lda_u32(add64(v38, splat64(360u64 as u64)), v1);
			v42 = ceq_r(v40, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v40, splat(1u32 as u32));
				v52 = i1e12054e54028215(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v44, a3, a4, a5);
				v53 = and_r(v52, v51);
				(v56, v57, v58, v59, v60) = (v44, splat(0u32 as u32), v53, splat(0u32 as u32), v43);
				'l6: loop {
					'b11: {
						v61 = any(&v56);
						if v61 {
							v69 = cle_r(v57, v51);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								'b16: {
									v75 = lda_u64(add64(a2, splat64(16u64 as u64)), v70);
									v80 = lda_u32(add64(v75, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v58)), R([vdupq_n_u32(0); 1]))), v70);
									v82 = ceq_r(v80, splat(0u32 as u32));
									v83 = and_r(v70, v82);
									v84 = bsl_r(v83, splat(0u32 as u32), v59);
									v85 = orr_r(v60, v83);
									v86 = bic_r(v70, v85);
									v87 = any(&v86);
									if v87 {
										'b17: {
											v92 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
											v93 = v92;
											v94 = and_r(v86, v93);
											v95 = any(&v94);
											if v95 {
												v104 = i7d4b297064f2f24b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, a1, a2, a3, v80, a4, a5);
												v105 = bsl_r(v94, v104, v92);
												v108 = v105;
												break 'b17;
											} else {
												v108 = v92;
												break 'b17;
											}
										}
										v109 = v108;
										v110 = and_r(v86, v109);
										v111 = bsl_r(v110, v80, v84);
										v112 = orr_r(v85, v110);
										v113 = bic_r(v86, v112);
										v116 = bsl_r(v113, and_r(add_r(v58, splat(1u32 as u32)), v51), v58);
										(v98, v99, v100) = (v112, v116, v111);
										break 'b16;
									} else {
										(v98, v99, v100) = (v85, v58, v84);
										break 'b16;
									}
								}
								v101 = bic_r(v70, v98);
								v102 = any(&v101);
								if v102 {
									v119 = bsl_r(v101, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57, v58, v59, v60) = (v101, v119, v99, v100, v98);
									continue 'l6;
								} else {
									(v63, v64) = (v98, v100);
									break 'b11;
								}
							} else {
								(v63, v64) = (v60, v59);
								break 'b11;
							}
						} else {
							(v63, v64) = (v60, v59);
							break 'b11;
						}
					}
					v65 = bic_r(v44, v63);
					v66 = bsl_r(v65, splat(0u32 as u32), v64);
					v49 = v66;
					break 'b5;
				}
			} else {
				v49 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v47 = ia106e33f752247d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, v25, a3, v30, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib86a034429347d90(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(v20, a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v20), R([vdupq_n_u32(0); 1]))), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 1]));
						v39 = bsl_w(v26, orr_r(v21, shlv64(v34, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v20), R([vdupq_n_u32(0); 1]))), splat(63)))), v21);
						if v27 {
							v43 = bsl_r(v26, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21) = (v26, v43, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = ibb9bd657ad9d6f03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `semi_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib891751c177fb82e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a1)[first(&v2) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v2) & 15] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i0433474c385d99f0(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
			v28 = v27;
			v29 = and_r(v2, v28);
			v30 = bic_r(v2, v29);
			v31 = any(&v30);
			if v31 {
				v37 = i0433474c385d99f0(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, a2, false, a3, a4);
				v38 = v37;
				v39 = bic_r(v30, v38);
				v41 = bsl_r(v30, bsl_r(v39, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
				v35 = v41;
				break 'b5;
			} else {
				v35 = splat((1i64 as i32) as u32);
				break 'b5;
			}
		} else {
			v33 = i03e2f38efa5841b4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, v15, a2, a3, v20);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `wv_fits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib91a203d0bb3e8e1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v21 = (l64(a0)[first(&v2) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = (l64(a1)[first(&v2) & 15] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a3)[first(&v2) & 15] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v41 = and_r(v40, splat(255u32 as u32));
			v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v46 = i85660f6b86189a37(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v41, a6);
			v48 = ceq_r(v46, R([vdupq_n_u32(0); 1]));
			v49 = and_r(v2, v48);
			v50 = bic_r(v2, v49);
			v51 = any(&v50);
			if v51 {
				(v59, v60, v61, v62) = (v50, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l6: loop {
					'b11: {
						v63 = any(&v59);
						if v63 {
							v71 = clt_r(v60, v45);
							v72 = and_r(v59, v71);
							v73 = any(&v72);
							if v73 {
								'b14: {
									v79 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v60))));
									v81 = add64(a0, cat_w(v79, R([vdupq_n_u32(0); 1])));
									v82 = lda_u32(v81, v72);
									v84 = ceq_r(v82, splat(3u32 as u32));
									v85 = and_r(v72, v84);
									v86 = any(&v85);
									if v86 {
										v89 = i77a678b9caa56076(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, v60);
										v93 = lda_u32(add64(a0, cat_w(add_r(v79, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v85);
										v96 = i77a678b9caa56076(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v98 = ne64(v89, v96);
										v99 = and_r(v85, v98);
										v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v61);
										v101 = orr_r(v62, v99);
										v102 = bic_r(v85, v101);
										(v105, v106, v107) = (v102, v101, v100);
										break 'b14;
									} else {
										(v105, v106, v107) = (v10, v62, v61);
										break 'b14;
									}
								}
								'b19: {
									v108 = bic_r(v72, v105);
									v109 = bic_r(v108, v106);
									v110 = any(&v109);
									if v110 {
										'b20: {
											v112 = lda_u32(v81, v109);
											v113 = ceq_r(v112, splat(2u32 as u32));
											v115 = orr_r(v113, ceq_r(v112, splat(4u32 as u32)));
											v117 = orr_r(v115, ceq_r(v112, splat(5u32 as u32)));
											v118 = v117;
											v119 = and_r(v109, v118);
											v120 = any(&v119);
											if v120 {
												v128 = i77a678b9caa56076(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, v41, a6, v60);
												v129 = i223e834898feb2c7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, a3, a4, v79);
												v131 = bsl_r(v119, ne64(v128, v129), v117);
												v134 = v131;
												break 'b20;
											} else {
												v134 = v117;
												break 'b20;
											}
										}
										v135 = v134;
										v136 = and_r(v109, v135);
										v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v107);
										v138 = orr_r(v106, v136);
										(v123, v124) = (v138, v137);
										break 'b19;
									} else {
										(v123, v124) = (v106, v107);
										break 'b19;
									}
								}
								v125 = bic_r(v72, v123);
								v126 = any(&v125);
								if v126 {
									v141 = bsl_r(v125, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62) = (v125, v141, v124, v123);
									continue 'l6;
								} else {
									(v65, v66) = (v123, v124);
									break 'b11;
								}
							} else {
								(v65, v66) = (v62, v61);
								break 'b11;
							}
						} else {
							(v65, v66) = (v62, v61);
							break 'b11;
						}
					}
					v67 = bic_r(v50, v65);
					v68 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
					v55 = v68;
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = i358bc7bcc8058975(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2, v30, a4, a5, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib939ed43be47d188(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v9 = (l64(a0)[first(&v3) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v16 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
				v18 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words1(splat(a1 as u32)); let ys = [0; 16]; let b = bits(&v3); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v19 = add_r(v18, splat(a1 as u32));
				v21 = cgt_r(v19, v16);
				v22 = and_r(v3, v21);
				v23 = any(&v22);
				if v23 {
					v29 = add64(a0, splat64(340u64 as u64));
					v31 = cgt_r(v18, v16);
					v32 = bic_r(v22, v31);
					{ let a = l64(v29); let xs = words1(sub_r(v19, bsl_r(v32, v16, v18))); let ys = [0; 16]; let b = bits(&v22); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					(v38, v39) = (v22, 4294967295u32);
					break 'b6;
				} else {
					(v38, v39) = (v6, v7);
					break 'b6;
				}
			}
			v40 = bic_r(v3, v38);
			v41 = bsl_r(v40, v18, splat(v39 as u32));
			v27 = v41;
			break 'b5;
		} else {
			v25 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `wave_semi_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib94f1c3411890a4f(cx: Cx) {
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
	i75edbf90a3a90c53(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9645e75c21710d6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v32: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, splat(0u32 as u32), splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(v25, v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v48 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v25))));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i72a8065c4e91a2e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = i72a8065c4e91a2e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = (words1(v25)[first(&v55) & 15] as u32);
								v79 = i4f4da817c41168a0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, v78);
								v80 = v79;
								v81 = and_r(v55, v80);
								v82 = any(&v81);
								if v82 {
									v90 = i72a8065c4e91a2e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v81, a0, v22, a2, a3, a4, v25);
									v91 = (words1(v25)[first(&v81) & 15] as u32);
									v92 = i39ce3a1f27bd231f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v81, a0, a1, v91);
									v94 = bsl_r(v81, ne64(v90, v92), v79);
									v97 = v94;
									break 'b15;
								} else {
									v97 = v79;
									break 'b15;
								}
							}
							v98 = v97;
							v99 = and_r(v55, v98);
							v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v74);
							v101 = orr_r(v75, v99);
							(v85, v86) = (v101, v100);
							break 'b14;
						} else {
							(v85, v86) = (v75, v74);
							break 'b14;
						}
					}
					v87 = bic_r(v41, v85);
					v88 = any(&v87);
					if v88 {
						v104 = bsl_r(v87, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27) = (v87, v104, v86, v85);
						continue 'l1;
					} else {
						(v30, v31) = (v85, v86);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

/// `layer_kept`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib97cce378f66d69c(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: i64;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	'b5: {
		v5 = k;
		v16 = (l64(a0)[first(&v5) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v5, v18);
		v20 = (l64(a2)[first(&v5) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v5, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v5) & 15] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v5, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v33 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v5), R([vdupq_n_u32(0); 1]));
			v34 = v33;
			v35 = and_r(v5, v34);
			v36 = bic_r(v5, v35);
			v37 = any(&v36);
			if v37 {
				v43 = lda_u64(a0, v36);
				v45 = lda_u32(add64(v43, splat64(220u64 as u64)), v36);
				v46 = ceq_r(v45, splat(0u32 as u32));
				v51 = orr_r(v46, cgt_r(splat(8u32.wrapping_mul(a1.wrapping_add(1u32)) as u32), v45));
				v52 = and_r(v36, v51);
				v53 = orr_r(v35, v52);
				v54 = bic_r(v36, v53);
				v55 = any(&v54);
				if v55 {
					v58 = lda_u64(a0, v54);
					v59 = (!0u32);
					v61 = (((216u32 & v59)) as i64);
					v63 = lda_u32(add64(v58, splat64(216u64 as u64)), v54);
					v67 = lo::<1, 2>(add64(splat64(v61 as u64), mul64(sx64(v63), splat64((1i64 as i64) as u64))));
					v69 = add_r(v67, splat(8u32.wrapping_mul(a1) as u32));
					v70 = lda_u64(a0, v54);
					v74 = lda_u32(add64(v70, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v54);
					v76 = ceq_r(v74, splat(0u32 as u32));
					v77 = and_r(v54, v76);
					v78 = orr_r(v53, v77);
					v79 = bic_r(v54, v78);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(a0, v79);
						v85 = cat_w(and_r(v69, splat(v59 as u32)), R([vdupq_n_u32(0); 1]));
						v88 = lda_u32(add64(v83, cat_w(v69, R([vdupq_n_u32(0); 1]))), v79);
						sta_u32(a2, v79, (lo::<1, 2>(add64(v85, mul64(sx64(v88), splat64((1i64 as i64) as u64))))));
						v94 = lda_u32(a2, v79);
						sta_u32(a3, v79, add_r(v94, v74));
						v97 = bsl_r(v79, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v41 = v97;
						break 'b5;
					} else {
						v41 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v41 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v41 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v39 = i9d20d5f585ecb6b3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v16, a1, v20, v25);
			v41 = splat(if v39 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98cd0dd727bba00(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib99932abdcb9894f(cx: Cx) {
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
	ic29be1c576dbf9f9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9a551f2b4fbad54(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(100864);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v111 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v51, v65, v68, false);
				v113 = fla((cx.fp as u64).wrapping_add(103936), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(103936), &v98, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v98, 216);
				v116 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v122 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(87040), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87040), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v131 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(83968), 64);
				cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(33792), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, splat64(v132 as u64), v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(110080), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110080), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v98, 104);
				v143 = fla((cx.fp as u64).wrapping_add(83968), 216);
				cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(19968), &v98, 216);
				v145 = fla((cx.fp as u64).wrapping_add(84152), 216);
				v146 = ld_u64(((cx.fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
				v148 = lda_u32(add64(v146, splat64(0u64 as u64)), v98);
				v151 = clt_r(v79, add_r(v148, splat(8u32 as u32)));
				v152 = and_r(v98, v151);
				v153 = any(&v152);
				if v153 {
					v156 = fla((cx.fp as u64).wrapping_add(44800), 288);
					iabfe03f727e1c264(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v152, v110, splat64(v128 as u64));
					v158 = fla((cx.fp as u64).wrapping_add(109056), 288);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(109056), &v152, 288);
					iaa2fdb482437c6c1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v152, splat64(v128 as u64), v129, v156, v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v163 = fla((cx.fp as u64).wrapping_add(54016), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v110);
			v165 = fla((cx.fp as u64).wrapping_add(99840), 216);
			cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(99840), &v98, 216);
			v167 = ld_u32(((cx.fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
			v168 = fla((cx.fp as u64).wrapping_add(60928), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(99840), &v98, 216);
			v172 = ld_u32(((cx.fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v173 = add_r(v167, v172);
			cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(33792), &v98, 64);
			v175 = ld_u64(((cx.fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
			v177 = lda_u32(add64(v175, splat64(4u64 as u64)), v98);
			v180 = clt_r(v79, mul_r(v173, v177));
			v181 = and_r(v98, v180);
			v182 = any(&v181);
			if v182 {
				v184 = fla((cx.fp as u64).wrapping_add(67840), 480);
				ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v181, v110, splat64(v128 as u64));
				v186 = fla((cx.fp as u64).wrapping_add(121344), 480);
				cpyb((cx.fp as u64).wrapping_add(67840), (cx.fp as u64).wrapping_add(121344), &v181, 480);
				v188 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v189 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v190 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v191 = fla((cx.fp as u64).wrapping_add(38172), 104);
				v192 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 104);
				v194 = lda_u32(add64(v188, splat64(36u64 as u64)), v181);
				v196 = cne_r(v194, splat(0u32 as u32));
				v197 = bic_r(v181, v196);
				icfcf2e81c252c5ae(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v181, splat64(v128 as u64), v129, v184, bsl_r(v197, v190, v192), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `item_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9b00fdc39c5e6ec(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v22: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v27: u32;
	'b4: {
		v2 = k;
		v10 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v17 = ic8d4cb842ccfed96(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, a1, v16);
				v19 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v15, v17);
				v20 = any(&v2);
				if v20 {
					v27 = v16.wrapping_add(1u32);
					if v20 {
						if ((v27 < v12)) {
							(v15, v16) = (v19, v27);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v23 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v22, 24301u64);
	return v23;
}

/// `po_key_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9e25adeb2ae4e5d(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words1(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words1(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
					continue 'l1;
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

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9eb7e5df3c8910b(cx: Cx, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

