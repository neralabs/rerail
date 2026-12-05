//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a87658b4290bbea(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v301: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v328: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v388: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: i64;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v627: bool;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v474: bool;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: u32;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: i64;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: i64;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: i64;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v546: bool;
	let mut v675: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: u32;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v594: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v53 = i5139f1c27dc3efb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = i82f28d7c2c38d404(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v55, a0, a1, a2, a3);
			(v61, v62) = (v55, v58);
			break 'b3;
		} else {
			(v61, v62) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b9: {
				v66 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v63, a0, a2);
				v69 = cne_r(and_r(v66, splat(65535u32 as u32)), splat(21u32 as u32));
				v70 = and_r(v63, v69);
				v71 = any(&v70);
				if v71 {
					sta_u32(a3, v70, a2);
					v77 = bsl_r(v70, splat(4u32 as u32), v62);
					v78 = orr_r(v61, v70);
					(v81, v82) = (v78, v77);
					break 'b9;
				} else {
					(v81, v82) = (v61, v62);
					break 'b9;
				}
			}
			v83 = bic_r(v63, v81);
			v84 = any(&v83);
			if v84 {
				v86 = add64(a0, splat64(8u64 as u64));
				v87 = lda_u64(v86, v83);
				v88 = add64(a0, splat64(40u64 as u64));
				v89 = lda_u64(v86, v83);
				v90 = ibcf05bb87e44a26c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v83, v87, v88, v89, a2);
				(v93, v94, v95, v96) = (v83, v90, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v97 = any(&v93);
						if v97 {
							v107 = cne_r(v94, splat(4294967295u32 as u32));
							v108 = and_r(v93, v107);
							v109 = any(&v108);
							if v109 {
								v112 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v108, a0, v94);
								v117 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v112, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v118 = and_r(v108, v117);
								v120 = ceq_r(v95, splat(0u32 as u32));
								v121 = bic_r(v118, v120);
								v123 = bsl_r(v118, bsl_r(v121, v96, v94), v96);
								v125 = bsl_r(v118, add_r(v95, splat(1u32 as u32)), v95);
								v126 = bic_r(v108, v81);
								v127 = any(&v126);
								if v127 {
									v130 = i7c24154ad217d4f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v126, a0, a2, v94);
									v131 = bsl_r(v126, v130, v94);
									(v93, v94, v95, v96) = (v126, v131, v125, v123);
									continue 'l12;
								} else {
									(v99, v100) = (v125, v123);
									break 'b17;
								}
							} else {
								(v99, v100) = (v95, v96);
								break 'b17;
							}
						} else {
							(v99, v100) = (v95, v96);
							break 'b17;
						}
					}
					'b22: {
						v102 = cne_r(v99, splat(1u32 as u32));
						v103 = and_r(v83, v102);
						v104 = any(&v103);
						if v104 {
							sta_u32(a3, v103, a2);
							v135 = bsl_r(v103, splat(5u32 as u32), v82);
							v136 = orr_r(v81, v103);
							(v139, v140) = (v136, v135);
							break 'b22;
						} else {
							(v139, v140) = (v81, v82);
							break 'b22;
						}
					}
					v141 = bic_r(v83, v139);
					v142 = any(&v141);
					if v142 {
						'b27: {
							v144 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v141, a0, v100, 29u32);
							v146 = cne_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v141, v146);
							v148 = any(&v147);
							if v148 {
								sta_u32(a3, v147, v100);
								v152 = bsl_r(v147, splat(6u32 as u32), v140);
								v153 = orr_r(v139, v147);
								(v156, v157) = (v153, v152);
								break 'b27;
							} else {
								(v156, v157) = (v139, v140);
								break 'b27;
							}
						}
						v158 = bic_r(v141, v156);
						v159 = any(&v158);
						if v159 {
							'b32: {
								v161 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v158, a0, a2, 28u32);
								v163 = cne_r(v161, splat(4294967295u32 as u32));
								v164 = and_r(v158, v163);
								v165 = any(&v164);
								if v165 {
									sta_u32(a3, v164, a2);
									v169 = bsl_r(v164, splat(7u32 as u32), v157);
									v170 = orr_r(v156, v164);
									(v173, v174) = (v170, v169);
									break 'b32;
								} else {
									(v173, v174) = (v156, v157);
									break 'b32;
								}
							}
							v175 = bic_r(v158, v173);
							v176 = any(&v175);
							if v176 {
								v178 = fla((cx.fp as u64).wrapping_add(1792), 8);
								v179 = idca5f9fdabb60408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v175, a0, v100, v178, a3);
								v181 = cne_r(v179, splat(4294967295u32 as u32));
								v182 = and_r(v175, v181);
								v183 = bsl_r(v182, v179, v174);
								v184 = orr_r(v173, v182);
								v185 = bic_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b39: {
										v189 = add64(a0, splat64(176u64 as u64));
										v190 = lda_u64(v189, v185);
										v191 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v192 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
										ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v185, a1, 0u32, v190, v191, v192, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v194 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v185, a0, v100, 30u32);
										v196 = cne_r(v194, splat(4294967295u32 as u32));
										v197 = and_r(v185, v196);
										v198 = any(&v197);
										if v198 {
											v201 = ib7410bc40fb04d9d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v197, a0, a1, a2, splat((-1i64 as i32) as u32), v194, a3);
											v203 = cne_r(v201, splat(4294967295u32 as u32));
											v204 = and_r(v197, v203);
											v205 = bsl_r(v204, v201, v183);
											v206 = orr_r(v184, v204);
											(v209, v210) = (v206, v205);
											break 'b39;
										} else {
											(v209, v210) = (v184, v183);
											break 'b39;
										}
									}
									v211 = bic_r(v185, v209);
									v212 = any(&v211);
									if v212 {
										v214 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v211, a0, a2, 27u32);
										v216 = ceq_r(v214, splat(4294967295u32 as u32));
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(4294967295u32 as u32), v210);
										v219 = orr_r(v209, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											'b46: {
												v224 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v220, a0, v214);
												v227 = cne_r(and_r(v224, splat(65535u32 as u32)), splat(23u32 as u32));
												v228 = and_r(v220, v227);
												v229 = any(&v228);
												if v229 {
													sta_u32(a3, v228, v214);
													v233 = bsl_r(v228, splat(8u32 as u32), v218);
													v234 = orr_r(v219, v228);
													(v237, v238) = (v234, v233);
													break 'b46;
												} else {
													(v237, v238) = (v219, v218);
													break 'b46;
												}
											}
											v239 = bic_r(v220, v237);
											v240 = any(&v239);
											if v240 {
												v242 = lda_u64(v86, v239);
												v243 = lda_u64(v86, v239);
												v244 = ibcf05bb87e44a26c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v239, v242, v88, v243, v214);
												(v247, v248, v249, v250, v251) = (v239, v244, v237, splat((0i64 as i32) as u32), v238);
												'l49: loop {
													'b54: {
														v252 = any(&v247);
														if v252 {
															v260 = cne_r(v248, splat(4294967295u32 as u32));
															v261 = and_r(v247, v260);
															v262 = any(&v261);
															if v262 {
																'b59: {
																	v265 = i91662018f09bf643(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v261, a0, v248);
																	v267 = ceq_r(v265, R([vdupq_n_u32(0); 1]));
																	v268 = and_r(v261, v267);
																	v269 = bic_r(v261, v268);
																	v270 = bic_r(v269, v249);
																	v271 = any(&v270);
																	if v271 {
																		'b60: {
																			v274 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v270, a0, v248);
																			v275 = and_r(v274, splat(65535u32 as u32));
																			v277 = ceq_r(v275, splat(25u32 as u32));
																			v278 = and_r(v270, v277);
																			v279 = bic_r(v270, v277);
																			v280 = any(&v278);
																			if v280 {
																				v290 = lda_u64(add64(a0, splat64(184u64 as u64)), v278);
																				v291 = i3eea4530b3499172(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v278, a0, a1, a2, v250, v290, v248, a3);
																				v293 = cne_r(v291, splat(4294967295u32 as u32));
																				v294 = and_r(v278, v293);
																				v295 = bsl_r(v294, v291, v251);
																				v296 = orr_r(v249, v294);
																				(v299, v300) = (v295, v296);
																				break 'b60;
																			} else {
																				(v299, v300) = (v251, v249);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v301 = any(&v279);
																			if v301 {
																				'b70: {
																					v304 = ceq_r(v275, splat(26u32 as u32));
																					v305 = and_r(v279, v304);
																					v306 = bic_r(v279, v304);
																					v307 = any(&v305);
																					if v307 {
																						'b71: {
																							v319 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v305, a0, v248, 33u32);
																							v321 = ceq_r(v319, splat(4294967295u32 as u32));
																							v322 = and_r(v305, v321);
																							v323 = any(&v322);
																							if v323 {
																								sta_u32(a3, v322, v248);
																								v331 = bsl_r(v322, splat(9u32 as u32), v299);
																								v332 = orr_r(v300, v322);
																								(v335, v336) = (v332, v331);
																								break 'b71;
																							} else {
																								(v335, v336) = (v300, v299);
																								break 'b71;
																							}
																						}
																						v337 = bic_r(v305, v268);
																						v338 = bic_r(v337, v335);
																						v339 = any(&v338);
																						if v339 {
																							'b83: {
																								v341 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v338, a0, v319);
																								v344 = cne_r(and_r(v341, splat(65535u32 as u32)), splat(25u32 as u32));
																								v345 = and_r(v338, v344);
																								v346 = any(&v345);
																								if v346 {
																									sta_u32(a3, v345, v319);
																									v350 = bsl_r(v345, splat(10u32 as u32), v336);
																									v351 = orr_r(v335, v345);
																									(v354, v355) = (v351, v350);
																									break 'b83;
																								} else {
																									(v354, v355) = (v335, v336);
																									break 'b83;
																								}
																							}
																							v356 = bic_r(v338, v268);
																							v357 = bic_r(v356, v354);
																							v358 = any(&v357);
																							if v358 {
																								v361 = lda_u64(add64(a0, splat64(192u64 as u64)), v357);
																								v362 = i3eea4530b3499172(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v357, a0, a1, a2, v250, v361, v319, a3);
																								v364 = cne_r(v362, splat(4294967295u32 as u32));
																								v365 = and_r(v357, v364);
																								v366 = bsl_r(v365, v362, v355);
																								v367 = orr_r(v354, v365);
																								(v326, v327) = (v366, v367);
																								break 'b70;
																							} else {
																								(v326, v327) = (v355, v354);
																								break 'b70;
																							}
																						} else {
																							(v326, v327) = (v336, v335);
																							break 'b70;
																						}
																					} else {
																						(v326, v327) = (v299, v300);
																						break 'b70;
																					}
																				}
																				v328 = any(&v306);
																				if v328 {
																					'b82: {
																						v371 = ceq_r(v275, splat(27u32 as u32));
																						v372 = and_r(v306, v371);
																						v373 = bic_r(v306, v371);
																						v374 = any(&v372);
																						if v374 {
																							'b84: {
																								v377 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v372, a0, v248, 35u32);
																								v379 = ceq_r(v377, splat(4294967295u32 as u32));
																								v380 = and_r(v372, v379);
																								v381 = any(&v380);
																								if v381 {
																									sta_u32(a3, v380, v248);
																									v391 = bsl_r(v380, splat(11u32 as u32), v326);
																									v392 = orr_r(v327, v380);
																									(v395, v396) = (v392, v391);
																									break 'b84;
																								} else {
																									(v395, v396) = (v327, v326);
																									break 'b84;
																								}
																							}
																							v397 = bic_r(v372, v268);
																							v398 = bic_r(v397, v395);
																							v399 = any(&v398);
																							if v399 {
																								'b93: {
																									v401 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v398, a0, v248, 36u32);
																									v403 = ceq_r(v401, splat(4294967295u32 as u32));
																									v404 = bic_r(v398, v403);
																									v405 = any(&v404);
																									if v405 {
																										v408 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v404, a0, v401);
																										v410 = bsl_r(v404, and_r(v408, splat(65535u32 as u32)), splat(0u32 as u32));
																										v413 = v410;
																										break 'b93;
																									} else {
																										v413 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v414 = ceq_r(v413, splat(31u32 as u32));
																									v416 = orr_r(v414, ceq_r(v413, splat(32u32 as u32)));
																									v417 = v416;
																									v418 = and_r(v398, v417);
																									v419 = any(&v418);
																									if v419 {
																										v421 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v418, a0, v377);
																										v423 = lda_u64(add64(a0, splat64(216u64 as u64)), v418);
																										v425 = bsl_r(v418, eq64(v421, v423), v416);
																										v428 = v425;
																										break 'b96;
																									} else {
																										v428 = v416;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v429 = v428;
																									v430 = and_r(v398, v429);
																									v431 = any(&v430);
																									if v431 {
																										'b102: {
																											v433 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v430, a0, v248, 34u32);
																											v435 = ceq_r(v433, splat(4294967295u32 as u32));
																											v436 = and_r(v430, v435);
																											v437 = any(&v436);
																											if v437 {
																												sta_u32(a3, v436, v248);
																												v449 = bsl_r(v436, splat(12u32 as u32), v396);
																												v450 = orr_r(v395, v436);
																												(v453, v454) = (v450, v449);
																												break 'b102;
																											} else {
																												(v453, v454) = (v395, v396);
																												break 'b102;
																											}
																										}
																										v455 = bic_r(v430, v268);
																										v456 = bic_r(v455, v453);
																										v457 = any(&v456);
																										if v457 {
																											'b114: {
																												v459 = v414;
																												v460 = and_r(v456, v459);
																												v461 = bic_r(v456, v459);
																												v462 = any(&v460);
																												if v462 {
																													'b117: {
																														v465 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v460, a0, v401, 39u32);
																														v467 = ceq_r(v465, splat(4294967295u32 as u32));
																														v468 = and_r(v460, v467);
																														v469 = any(&v468);
																														if v469 {
																															sta_u32(a3, v468, v401);
																															v477 = bsl_r(v468, splat(16u32 as u32), v454);
																															v478 = orr_r(v453, v468);
																															(v481, v482) = (v478, v477);
																															break 'b117;
																														} else {
																															(v481, v482) = (v453, v454);
																															break 'b117;
																														}
																													}
																													v483 = bic_r(v460, v268);
																													v484 = bic_r(v483, v481);
																													v485 = any(&v484);
																													if v485 {
																														v487 = lda_u64(v189, v484);
																														v488 = sx64(v250);
																														v489 = ((-1i64 as i32) as i64);
																														v491 = lda_u64(add64(a0, splat64(208u64 as u64)), v484);
																														v492 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v465);
																														ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a1, 1u32, v487, v191, v488, splat64(v489 as u64), v491, v492);
																														v494 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v401, 30u32);
																														v496 = cne_r(v494, splat(4294967295u32 as u32));
																														v497 = and_r(v484, v496);
																														v498 = any(&v497);
																														if v498 {
																															v501 = ib7410bc40fb04d9d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v497, a0, a1, a2, v250, v494, a3);
																															v503 = cne_r(v501, splat(4294967295u32 as u32));
																															v504 = and_r(v497, v503);
																															v505 = bsl_r(v504, v501, v482);
																															v506 = orr_r(v481, v504);
																															(v472, v473) = (v505, v506);
																															break 'b114;
																														} else {
																															(v472, v473) = (v482, v481);
																															break 'b114;
																														}
																													} else {
																														(v472, v473) = (v482, v481);
																														break 'b114;
																													}
																												} else {
																													(v472, v473) = (v454, v453);
																													break 'b114;
																												}
																											}
																											'b126: {
																												v474 = any(&v461);
																												if v474 {
																													'b130: {
																														v509 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v461, a0, v401, 35u32);
																														v511 = ceq_r(v509, splat(4294967295u32 as u32));
																														v512 = and_r(v461, v511);
																														v513 = any(&v512);
																														if v513 {
																															sta_u32(a3, v512, v401);
																															v523 = bsl_r(v512, splat(17u32 as u32), v472);
																															v524 = orr_r(v473, v512);
																															(v527, v528) = (v524, v523);
																															break 'b130;
																														} else {
																															(v527, v528) = (v473, v472);
																															break 'b130;
																														}
																													}
																													v529 = bic_r(v461, v268);
																													v530 = bic_r(v529, v527);
																													v531 = any(&v530);
																													if v531 {
																														v533 = lda_u64(v189, v530);
																														v534 = sx64(v250);
																														v535 = ((-1i64 as i32) as i64);
																														v537 = lda_u64(add64(a0, splat64(208u64 as u64)), v530);
																														v538 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v530, a0, v509);
																														ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v530, a1, 1u32, v533, v191, v534, splat64(v535 as u64), v537, v538);
																														(v542, v543, v544, v545) = (v530, splat(0u32 as u32), v528, v527);
																														'l138: loop {
																															v546 = any(&v542);
																															if v546 {
																																v549 = clt_r(v543, splat(2u32 as u32));
																																v550 = and_r(v542, v549);
																																v551 = any(&v550);
																																if v551 {
																																	'b147: {
																																		v555 = ceq_r(v543, splat(0u32 as u32));
																																		v556 = bic_r(v550, v555);
																																		v558 = (words1(bsl_r(v556, splat(36u32 as u32), splat(34u32 as u32)))[first(&v550) & 7] as u32);
																																		v559 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v550, a0, v401, v558);
																																		v561 = ceq_r(v559, splat(4294967295u32 as u32));
																																		v562 = and_r(v550, v561);
																																		v563 = any(&v562);
																																		if v563 {
																																			sta_u32(a3, v562, v401);
																																			v567 = bsl_r(v562, splat(18u32 as u32), v544);
																																			v568 = orr_r(v545, v562);
																																			(v571, v572) = (v568, v567);
																																			break 'b147;
																																		} else {
																																			(v571, v572) = (v545, v544);
																																			break 'b147;
																																		}
																																	}
																																	'b150: {
																																		v573 = bic_r(v550, v571);
																																		v574 = any(&v573);
																																		if v574 {
																																			v576 = lda_u64(v189, v573);
																																			v577 = cat_w(v543, R([vdupq_n_u32(0); 1]));
																																			ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v573, a1, 2u32, v576, v191, v534, splat64(v535 as u64), v577, cat_w(v559, R([vdupq_n_u32(0); 1])));
																																			v580 = i7530867c3237b9b0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v573, a0, a1, v559, a3);
																																			v582 = cne_r(v580, splat(4294967295u32 as u32));
																																			v583 = and_r(v573, v582);
																																			v584 = bsl_r(v583, v580, v572);
																																			v585 = orr_r(v571, v583);
																																			(v588, v589) = (v585, v584);
																																			break 'b150;
																																		} else {
																																			(v588, v589) = (v571, v572);
																																			break 'b150;
																																		}
																																	}
																																	v590 = bic_r(v550, v588);
																																	v591 = any(&v590);
																																	if v591 {
																																		v594 = bsl_r(v590, add_r(v543, splat(1u32 as u32)), v543);
																																		(v542, v543, v544, v545) = (v590, v594, v589, v588);
																																		continue 'l138;
																																	} else {
																																		(v516, v517) = (v588, v589);
																																		break 'b126;
																																	}
																																} else {
																																	(v516, v517) = (v545, v544);
																																	break 'b126;
																																}
																															} else {
																																(v516, v517) = (v545, v544);
																																break 'b126;
																															}
																														}
																													} else {
																														(v516, v517) = (v527, v528);
																														break 'b126;
																													}
																												} else {
																													(v516, v517) = (v473, v472);
																													break 'b126;
																												}
																											}
																											v518 = bic_r(v456, v268);
																											v519 = bic_r(v518, v516);
																											v520 = any(&v519);
																											if v520 {
																												v597 = lda_u64(v189, v519);
																												v598 = sx64(v250);
																												v599 = ((-1i64 as i32) as i64);
																												ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v519, a1, 2u32, v597, v191, v598, splat64(v599 as u64), splat64(v599 as u64), cat_w(v433, R([vdupq_n_u32(0); 1])));
																												v602 = i7530867c3237b9b0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v519, a0, a1, v433, a3);
																												v604 = cne_r(v602, splat(4294967295u32 as u32));
																												v605 = and_r(v519, v604);
																												v606 = bsl_r(v605, v602, v517);
																												v607 = orr_r(v516, v605);
																												v608 = bic_r(v519, v607);
																												v610 = bsl_r(v608, add_r(v250, splat((1i64 as i32) as u32)), v250);
																												v611 = orr_r(v268, v608);
																												(v440, v441, v442, v443) = (v611, v607, v610, v606);
																												break 'b101;
																											} else {
																												(v440, v441, v442, v443) = (v268, v516, v250, v517);
																												break 'b101;
																											}
																										} else {
																											(v440, v441, v442, v443) = (v268, v453, v250, v454);
																											break 'b101;
																										}
																									} else {
																										(v440, v441, v442, v443) = (v268, v395, v250, v396);
																										break 'b101;
																									}
																								}
																								v444 = bic_r(v398, v440);
																								v445 = bic_r(v444, v441);
																								v446 = any(&v445);
																								if v446 {
																									v614 = lda_u64(v189, v445);
																									v615 = sx64(v442);
																									v616 = ((-1i64 as i32) as i64);
																									v618 = lda_u64(add64(a0, splat64(200u64 as u64)), v445);
																									v619 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v445, a0, v377);
																									ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v445, a1, 1u32, v614, v191, v615, splat64(v616 as u64), v618, v619);
																									(v623, v624, v625, v626) = (v445, splat(0u32 as u32), v443, v441);
																									'l107: loop {
																										v627 = any(&v623);
																										if v627 {
																											v630 = clt_r(v624, splat(2u32 as u32));
																											v631 = and_r(v623, v630);
																											v632 = any(&v631);
																											if v632 {
																												'b127: {
																													v636 = ceq_r(v624, splat(0u32 as u32));
																													v637 = bic_r(v631, v636);
																													v639 = (words1(bsl_r(v637, splat(36u32 as u32), splat(34u32 as u32)))[first(&v631) & 7] as u32);
																													v640 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v631, a0, v248, v639);
																													v642 = ceq_r(v640, splat(4294967295u32 as u32));
																													v643 = and_r(v631, v642);
																													v644 = any(&v643);
																													if v644 {
																														sta_u32(a3, v643, v248);
																														v648 = bsl_r(v643, splat(12u32 as u32), v625);
																														v649 = orr_r(v626, v643);
																														(v652, v653) = (v649, v648);
																														break 'b127;
																													} else {
																														(v652, v653) = (v626, v625);
																														break 'b127;
																													}
																												}
																												'b137: {
																													v654 = bic_r(v631, v652);
																													v655 = any(&v654);
																													if v655 {
																														v657 = lda_u64(v189, v654);
																														v658 = cat_w(v624, R([vdupq_n_u32(0); 1]));
																														ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v654, a1, 2u32, v657, v191, v615, splat64(v616 as u64), v658, cat_w(v640, R([vdupq_n_u32(0); 1])));
																														v661 = i7530867c3237b9b0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v654, a0, a1, v640, a3);
																														v663 = cne_r(v661, splat(4294967295u32 as u32));
																														v664 = and_r(v654, v663);
																														v665 = bsl_r(v664, v661, v653);
																														v666 = orr_r(v652, v664);
																														(v669, v670) = (v666, v665);
																														break 'b137;
																													} else {
																														(v669, v670) = (v652, v653);
																														break 'b137;
																													}
																												}
																												v671 = bic_r(v631, v669);
																												v672 = any(&v671);
																												if v672 {
																													v675 = bsl_r(v671, add_r(v624, splat(1u32 as u32)), v624);
																													(v623, v624, v625, v626) = (v671, v675, v670, v669);
																													continue 'l107;
																												} else {
																													(v384, v385, v386, v387) = (v440, v670, v669, v442);
																													break 'b82;
																												}
																											} else {
																												(v384, v385, v386, v387) = (v440, v625, v626, v442);
																												break 'b82;
																											}
																										} else {
																											(v384, v385, v386, v387) = (v440, v625, v626, v442);
																											break 'b82;
																										}
																									}
																								} else {
																									(v384, v385, v386, v387) = (v440, v443, v441, v442);
																									break 'b82;
																								}
																							} else {
																								(v384, v385, v386, v387) = (v268, v396, v395, v250);
																								break 'b82;
																							}
																						} else {
																							(v384, v385, v386, v387) = (v268, v326, v327, v250);
																							break 'b82;
																						}
																					}
																					v388 = any(&v373);
																					if v388 {
																						sta_u32(a3, v373, v248);
																						v679 = bsl_r(v373, splat(13u32 as u32), v385);
																						v680 = orr_r(v386, v373);
																						(v310, v311, v312, v313) = (v384, v680, v387, v679);
																						break 'b67;
																					} else {
																						(v310, v311, v312, v313) = (v384, v386, v387, v385);
																						break 'b67;
																					}
																				} else {
																					(v310, v311, v312, v313) = (v268, v327, v250, v326);
																					break 'b67;
																				}
																			} else {
																				(v310, v311, v312, v313) = (v268, v300, v250, v299);
																				break 'b67;
																			}
																		}
																		v314 = bic_r(v270, v310);
																		v315 = bic_r(v314, v311);
																		v317 = bsl_r(v315, add_r(v312, splat((1i64 as i32) as u32)), v312);
																		(v283, v284, v285) = (v311, v317, v313);
																		break 'b59;
																	} else {
																		(v283, v284, v285) = (v249, v250, v251);
																		break 'b59;
																	}
																}
																v286 = bic_r(v261, v283);
																v287 = any(&v286);
																if v287 {
																	v683 = i7c24154ad217d4f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v286, a0, v214, v248);
																	v684 = bsl_r(v286, v683, v248);
																	(v247, v248, v249, v250, v251) = (v286, v684, v283, v284, v285);
																	continue 'l49;
																} else {
																	(v254, v255) = (v283, v285);
																	break 'b54;
																}
															} else {
																(v254, v255) = (v249, v251);
																break 'b54;
															}
														} else {
															(v254, v255) = (v249, v251);
															break 'b54;
														}
													}
													v256 = bic_r(v239, v254);
													v257 = bsl_r(v256, splat(4294967295u32 as u32), v255);
													v74 = v257;
													break 'b8;
												}
											} else {
												v74 = v238;
												break 'b8;
											}
										} else {
											v74 = v218;
											break 'b8;
										}
									} else {
										v74 = v210;
										break 'b8;
									}
								} else {
									v74 = v183;
									break 'b8;
								}
							} else {
								v74 = v174;
								break 'b8;
							}
						} else {
							v74 = v157;
							break 'b8;
						}
					} else {
						v74 = v140;
						break 'b8;
					}
				}
			} else {
				v74 = v82;
				break 'b8;
			}
		} else {
			v74 = v62;
			break 'b8;
		}
	}
	return v74;
}

/// `k0_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ae424377b4a6316(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v52: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v26 = i739ca91fcaa49d09(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a0, a2);
			id2717653f782c338(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a1, 3u32, v35, v36, v37, (0i64 as i64), (0i64 as i64), (0i64 as i64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						id2717653f782c338(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((cx.fp as u64).wrapping_add(1280), 8);
							v100 = ic9f79345acf0fa55(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v94, splat64(a0 as u64), a2, v99);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v103)] as u32));
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v124 = ld64n((cx.fp as u64).wrapping_add(1280) as u64);
							id2717653f782c338(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v118, a1, 5u32, v122, v123, v124, (0i64 as i64), (0i64 as i64), (0i64 as i64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							iccea26f22483e9a3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64), (0i64 as i64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v131)] as u32));
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4af4eb9b3d5bcee6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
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
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0) & 7] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0) & 7] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0) & 7] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = ia19d72e9bd4786c9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i5e584e0ab1e5a344(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b07ed6ae7df64b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i46403865e3e89aa4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = ice176cee0bb0c806(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = i8a1b30256f4025fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b187975a93b44d3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = ic60de60df8b1d3ea(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b18c9030a1dcb7e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v136: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v167: bool;
	let mut v199: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v223: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v211: R<2>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v268: R<2>;
	let mut v250: bool;
	let mut v259: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v327: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v343: R<2>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v366: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v382: R<2>;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v356: R<2>;
	let mut v311: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v435: bool;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v445: R<2>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v455: R<1>;
	let mut v456: R<2>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v481: R<2>;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v506: R<2>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v525: R<2>;
	let mut v530: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v545: R<2>;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v33 = (l64(a0)[first(&v8) & 7] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v8, v35);
		v37 = any(&v36);
		if v37 {
			v39 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v42 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v8);
			v46 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
			v51 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v55 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v46, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
			v59 = cne_r(and_r(ge64(v47, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v60 = bic_r(v8, v59);
			v61 = bsl_w(v60, v55, splat64(18446744073709551615u64 as u64));
			v65 = cne_r(and_r(ceq_r(v42, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
			v66 = and_r(v8, v65);
			v67 = bic_r(v8, v65);
			v68 = bsl_w(v66, v51, splat64(0u64 as u64));
			v69 = any(&v67);
			if v69 {
				'b8: {
					v75 = add_r(a1, splat(48u32 as u32));
					v78 = lda_u32(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 1]))), v67);
					v80 = v78;
					v81 = (18446744073709551608u64 as u32);
					v82 = and_r(v75, splat(v81 as u32));
					v85 = bsl_r(v67, add_r(v82, mul_r(v80, splat(8u32 as u32))), splat(0u32 as u32));
					v89 = cne_r(and_r(ceq_r(v42, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v90 = and_r(v67, v89);
					v91 = bic_r(v67, v89);
					v92 = any(&v90);
					if v92 {
						v95 = mul64(v39, v47);
						v97 = lo::<1, 2>(shr64(v95, (6u64 as u32) % 64));
						v99 = and_r((lo::<1, 2>(v95)), splat(63u32 as u32));
						v101 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v104 = lda_u64(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 1]))), v90);
						v108 = lda_u64(add64(a0, cat_w(add_r(v101, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v90);
						v111 = shrv64(v104, and_r(lo::<1, 2>(cat_w(and_r(v99, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v112 = shl64(v108, (1u64 as u32) % 64);
						v120 = bsl_w(v90, add64(v51, and_r(orr_r(v111, shlv64(v112, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v99), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v61)), splat64(0u64 as u64));
						v123 = v120;
						break 'b8;
					} else {
						v123 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				'b13: {
					v124 = any(&v91);
					if v124 {
						'b16: {
							v129 = cne_r(and_r(ceq_r(v42, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v130 = and_r(v91, v129);
							v131 = bic_r(v91, v129);
							v132 = any(&v130);
							if v132 {
								'b17: {
									v141 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v130);
									v145 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v130);
									v146 = bsl_w(v130, v145, splat64(0u64 as u64));
									v149 = sar64(v141, ((16i64 as i64) as u32) % 64);
									v150 = and_r(v141, splat64(65535u64 as u64));
									v151 = mul64(v39, v149);
									v155 = bsl_w(v130, add64(v151, shr64(mul64(v39, v150), (16u64 as u32) % 64)), splat64(0u64 as u64));
									v157 = and_r(eq64(v47, splat64(0u64 as u64)), splat(1));
									v159 = bsl_w(v130, mul64(v39, v47), splat64(0u64 as u64));
									v161 = cne_r(v157, splat((0i64 as i32) as u32));
									v162 = bic_r(v130, v161);
									v163 = any(&v162);
									if v163 {
										v170 = lo::<1, 2>(shr64(v159, (6u64 as u32) % 64));
										v172 = and_r((lo::<1, 2>(v159)), splat(63u32 as u32));
										v174 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v177 = lda_u64(add64(a0, cat_w(v174, R([vdupq_n_u32(0); 1]))), v162);
										v181 = lda_u64(add64(a0, cat_w(add_r(v174, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v162);
										v184 = shrv64(v177, and_r(lo::<1, 2>(cat_w(and_r(v172, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
										v185 = shl64(v181, (1u64 as u32) % 64);
										v192 = bsl_w(v162, and_r(orr_r(v184, shlv64(v185, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v172), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v61), splat64(0u64 as u64));
										v195 = v192;
										break 'b17;
									} else {
										v195 = splat64(0u64 as u64);
										break 'b17;
									}
								}
								v199 = bsl_w(v130, add64(add64(add64(v51, v155), v146), v195), splat64(0u64 as u64));
								v166 = v199;
								break 'b16;
							} else {
								v166 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						'b22: {
							v167 = any(&v131);
							if v167 {
								'b25: {
									v204 = cne_r(and_r(ceq_r(v42, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
									v205 = and_r(v131, v204);
									v206 = bic_r(v131, v204);
									v207 = any(&v205);
									if v207 {
										'b27: {
											v216 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
											v218 = bsl_w(v205, cat_w(v216, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
											v223 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v218)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v227 = cne_r(and_r(ge64(v218, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v228 = bic_r(v205, v227);
											v230 = bsl_w(v205, bsl_w(v228, v223, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v234 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
											v235 = cat_w(v234, R([vdupq_n_u32(0); 1]));
											v236 = add_r(a1, splat(56u32 as u32));
											v239 = lda_u32(add64(a0, cat_w(v236, R([vdupq_n_u32(0); 1]))), v205);
											v241 = v239;
											v242 = and_r(v236, splat(v81 as u32));
											v245 = bsl_r(v205, add_r(v242, mul_r(v241, splat(8u32 as u32))), splat(0u32 as u32));
											v246 = bsl_w(v205, v235, splat64(0u64 as u64));
											if v207 {
												(v252, v253, v254, v255, v256, v257) = (v205, v246, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v12);
												'l26: loop {
													'b37: {
														v259 = bsl_w(v252, sub64(v253, v254), v255);
														v263 = cne_r(and_r(lt64(splat64(1u64 as u64), v259), splat(1)), splat((0i64 as i32) as u32));
														v264 = and_r(v252, v263);
														v265 = bic_r(v252, v263);
														v266 = any(&v264);
														if v266 {
															v273 = add64(v254, shr64(v259, (1u64 as u32) % 64));
															v274 = mul64(v273, v218);
															v276 = lo::<1, 2>(shr64(v274, (6u64 as u32) % 64));
															v278 = and_r((lo::<1, 2>(v274)), splat(63u32 as u32));
															v280 = add_r(v245, R(core::array::from_fn(|r| vshlq_u32(v276.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
															v283 = lda_u64(add64(a0, cat_w(v280, R([vdupq_n_u32(0); 1]))), v264);
															v287 = lda_u64(add64(a0, cat_w(add_r(v280, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
															v290 = shrv64(v283, and_r(lo::<1, 2>(cat_w(and_r(v278, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
															v291 = shl64(v287, (1u64 as u32) % 64);
															v301 = cne_r(and_r(ge64(v39, and_r(orr_r(v290, shlv64(v291, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v278), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v230)), splat(1)), splat((0i64 as i32) as u32));
															v302 = bic_r(v264, v301);
															v303 = bsl_w(v302, v254, v273);
															v304 = bsl_w(v302, v273, v253);
															v305 = bsl_w(v264, v303, v254);
															v306 = bsl_w(v264, v304, v253);
															(v309, v310) = (v305, v306);
															break 'b37;
														} else {
															(v309, v310) = (v254, v253);
															break 'b37;
														}
													}
													v311 = bsl_w(v265, v309, v256);
													v312 = orr_r(v257, v265);
													v313 = bic_r(v252, v312);
													v314 = any(&v313);
													if v314 {
														(v252, v253, v254, v255, v256, v257) = (v313, v310, v309, v259, v311, v312);
														continue 'l26;
													} else {
														v268 = v311;
														break 'b27;
													}
												}
											} else {
												v268 = splat64(0u64 as u64);
												break 'b27;
											}
										}
										if v207 {
											v318 = mul64(v268, v47);
											v320 = lo::<1, 2>(shr64(v318, (6u64 as u32) % 64));
											v322 = and_r((lo::<1, 2>(v318)), splat(63u32 as u32));
											v324 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v327 = lda_u64(add64(a0, cat_w(v324, R([vdupq_n_u32(0); 1]))), v205);
											v331 = lda_u64(add64(a0, cat_w(add_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
											v334 = shrv64(v327, and_r(lo::<1, 2>(cat_w(and_r(v322, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v335 = shl64(v331, (1u64 as u32) % 64);
											v343 = bsl_w(v205, add64(v51, and_r(orr_r(v334, shlv64(v335, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v322), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v61)), splat64(0u64 as u64));
											v249 = v343;
											break 'b25;
										} else {
											v249 = splat64(0u64 as u64);
											break 'b25;
										}
									} else {
										v249 = splat64(0u64 as u64);
										break 'b25;
									}
								}
								'b36: {
									v250 = any(&v206);
									if v250 {
										'b38: {
											v349 = cne_r(and_r(ceq_r(v42, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
											v350 = and_r(v206, v349);
											v351 = bic_r(v206, v349);
											v352 = any(&v350);
											if v352 {
												v361 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v350);
												v362 = cat_w(v361, R([vdupq_n_u32(0); 1]));
												v366 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v361, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v370 = cne_r(and_r(ge64(v362, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v371 = bic_r(v350, v370);
												v372 = bsl_w(v371, v366, splat64(18446744073709551615u64 as u64));
												v373 = mul64(v39, v362);
												v375 = lo::<1, 2>(shr64(v373, (6u64 as u32) % 64));
												v377 = and_r((lo::<1, 2>(v373)), splat(63u32 as u32));
												v379 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v375.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v382 = lda_u64(add64(a0, cat_w(v379, R([vdupq_n_u32(0); 1]))), v350);
												v386 = lda_u64(add64(a0, cat_w(add_r(v379, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v350);
												v389 = shrv64(v382, and_r(lo::<1, 2>(cat_w(and_r(v377, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v390 = shl64(v386, (1u64 as u32) % 64);
												v396 = and_r(orr_r(v389, shlv64(v390, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v377), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v372);
												v397 = add_r(a1, splat(56u32 as u32));
												v400 = lda_u32(add64(a0, cat_w(v397, R([vdupq_n_u32(0); 1]))), v350);
												v402 = v400;
												v403 = and_r(v397, splat(v81 as u32));
												v405 = add_r(v403, mul_r(v402, splat(8u32 as u32)));
												v406 = mul64(v396, v47);
												v408 = lo::<1, 2>(shr64(v406, (6u64 as u32) % 64));
												v410 = and_r((lo::<1, 2>(v406)), splat(63u32 as u32));
												v412 = add_r(v405, R(core::array::from_fn(|r| vshlq_u32(v408.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v415 = lda_u64(add64(a0, cat_w(v412, R([vdupq_n_u32(0); 1]))), v350);
												v419 = lda_u64(add64(a0, cat_w(add_r(v412, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v350);
												v422 = shrv64(v415, and_r(lo::<1, 2>(cat_w(and_r(v410, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v423 = shl64(v419, (1u64 as u32) % 64);
												v431 = bsl_w(v350, add64(v51, and_r(orr_r(v422, shlv64(v423, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v410), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v61)), splat64(0u64 as u64));
												v434 = v431;
												break 'b38;
											} else {
												v434 = splat64(0u64 as u64);
												break 'b38;
											}
										}
										'b43: {
											v435 = any(&v351);
											if v435 {
												v440 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v351);
												v441 = cat_w(v440, R([vdupq_n_u32(0); 1]));
												v445 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v440, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v449 = cne_r(and_r(ge64(v441, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v450 = bic_r(v351, v449);
												v451 = bsl_w(v450, v445, splat64(18446744073709551615u64 as u64));
												v455 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v351);
												v456 = cat_w(v455, R([vdupq_n_u32(0); 1]));
												v457 = add_r(a1, splat(56u32 as u32));
												v460 = lda_u32(add64(a0, cat_w(v457, R([vdupq_n_u32(0); 1]))), v351);
												v462 = v460;
												v463 = and_r(v457, splat(v81 as u32));
												v465 = add_r(v463, mul_r(v462, splat(8u32 as u32)));
												v470 = shl64(add64(shr64(add64(mul64(v456, v47), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v471 = shr64(v39, (7u64 as u32) % 64);
												v472 = mul64(v471, v47);
												v474 = lo::<1, 2>(shr64(v472, (6u64 as u32) % 64));
												v476 = and_r((lo::<1, 2>(v472)), splat(63u32 as u32));
												v478 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v474.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v481 = lda_u64(add64(a0, cat_w(v478, R([vdupq_n_u32(0); 1]))), v351);
												v485 = lda_u64(add64(a0, cat_w(add_r(v478, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v351);
												v488 = shrv64(v481, and_r(lo::<1, 2>(cat_w(and_r(v476, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v489 = shl64(v485, (1u64 as u32) % 64);
												v495 = and_r(orr_r(v488, shlv64(v489, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v476), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v61);
												v497 = add64(v470, mul64(v471, v441));
												v499 = lo::<1, 2>(shr64(v497, (6u64 as u32) % 64));
												v501 = and_r((lo::<1, 2>(v497)), splat(63u32 as u32));
												v503 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v499.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v506 = lda_u64(add64(a0, cat_w(v503, R([vdupq_n_u32(0); 1]))), v351);
												v510 = lda_u64(add64(a0, cat_w(add_r(v503, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v351);
												v513 = shrv64(v506, and_r(lo::<1, 2>(cat_w(and_r(v501, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v514 = shl64(v510, (1u64 as u32) % 64);
												v520 = and_r(orr_r(v513, shlv64(v514, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v501), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v451);
												v521 = and_r(v520, splat64(127u64 as u64));
												v522 = shr64(v520, (7u64 as u32) % 64);
												v525 = add64(v522, mul64(and_r(v39, splat64(127u64 as u64)), v521));
												v530 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v521)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v534 = cne_r(and_r(ge64(v521, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v535 = bic_r(v351, v534);
												v536 = bsl_w(v535, v530, splat64(18446744073709551615u64 as u64));
												v538 = lo::<1, 2>(shr64(v525, (6u64 as u32) % 64));
												v540 = and_r((lo::<1, 2>(v525)), splat(63u32 as u32));
												v542 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v538.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v545 = lda_u64(add64(a0, cat_w(v542, R([vdupq_n_u32(0); 1]))), v351);
												v549 = lda_u64(add64(a0, cat_w(add_r(v542, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v351);
												v552 = shrv64(v545, and_r(lo::<1, 2>(cat_w(and_r(v540, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v553 = shl64(v549, (1u64 as u32) % 64);
												v559 = and_r(orr_r(v552, shlv64(v553, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v540), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v536);
												v562 = bsl_w(v351, add64(add64(v51, v495), v559), v434);
												v565 = v562;
												break 'b43;
											} else {
												v565 = v434;
												break 'b43;
											}
										}
										v566 = bsl_w(v206, v565, v249);
										v355 = v566;
										break 'b36;
									} else {
										v355 = v249;
										break 'b36;
									}
								}
								v356 = bsl_w(v131, v355, v166);
								v210 = v356;
								break 'b22;
							} else {
								v210 = v166;
								break 'b22;
							}
						}
						v211 = bsl_w(v91, v210, v123);
						v135 = v211;
						break 'b13;
					} else {
						v135 = v123;
						break 'b13;
					}
				}
				v136 = bsl_w(v67, v135, v68);
				v73 = v136;
				break 'b5;
			} else {
				v73 = v68;
				break 'b5;
			}
		} else {
			v71 = i09983e0c485200f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v33, a1, a2);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b305c43cd20270e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v21 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v23 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v21)));
	v29 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v35 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v37 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v35)));
	v43 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v49 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v55 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v57 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v55)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v23, v29), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v37, v43), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v57, |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	id8e2404e305d18e2(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b37488258036b85(cx: Cx) {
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
	i48c092cc5abed59a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b4eee1adebe0948(cx: Cx) {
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
	i2ce68be53f53f4ef(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enc_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5422528f5d7c07(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i94136ea543843865(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			i21b906fe605fda4e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b73c8475ffcb7fc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v21));
		v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v25), 1);
		v29 = add_r(v28, splat(20u32 as u32));
		v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v29), 1);
		v34 = ceq_r(v32, splat(0u32 as u32));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v21, a4);
			v39 = add_r(v38, splat(4u32 as u32));
			v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
			v43 = i73dc7f157f8ff9a4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a1, v42);
			v44 = bsl_r(v35, v43, splat(4294967295u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b953f0061a90d1f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bb7e44387de0f45(cx: Cx) {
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
	id5d5c91cae1bf5b3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bca3b630202d6c1(cx: Cx) {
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
	iad8ade38a3690157(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4be9bf740062c178(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v28: u32;
	let mut v33: R<1>;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20, v21) = (v2, 0u32, v11, v6);
			'l3: loop {
				'b7: {
					v28 = (((base_on(&v18, (a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v19)))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v28 == 6u32)) {
						v38 = if any(&v18) { true } else { v20 };
						v39 = orr_r(v21, v18);
						(v42, v43) = (v39, v38);
						break 'b7;
					} else {
						(v42, v43) = (v21, v20);
						break 'b7;
					}
				}
				v44 = bic_r(v18, v42);
				v45 = any(&v44);
				if v45 {
					v48 = if any(&v44) { v19.wrapping_add(1u32) } else { v19 };
					if v45 {
						v51 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v48 < v51)) {
							(v18, v19, v20, v21) = (v44, v48, v43, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v42, v43);
							break 'b4;
						}
					} else {
						(v31, v32) = (v42, v43);
						break 'b4;
					}
				} else {
					(v31, v32) = (v42, v43);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v6, v11);
			break 'b4;
		}
	}
	v33 = bic_r(v2, v31);
	return (if any(&v33) { false } else { v32 });
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bf37ff853e667ee(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v23 = (cx.fp as u64).wrapping_add(19968);
			i522264eed8f62185(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = (cx.fp as u64).wrapping_add(63488);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 368), [(v23 as u64); 8], &v0, 368);
			v28 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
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
								v49 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v18, v33);
								v50 = fla((cx.fp as u64).wrapping_add(39168), 80);
								ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v49);
								v52 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v45, 80);
								v54 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, v50, v33, splat(2u32 as u32));
								v55 = eq64(v54, a3);
								v56 = v55;
								v57 = and_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v61 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v18, v33);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v61);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v57, 80);
									v64 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, v50, v33, splat(3u32 as u32));
									v66 = bsl_r(v57, eq64(v64, a4), v55);
									v69 = v66;
									break 'b12;
								} else {
									v69 = v55;
									break 'b12;
								}
							}
							'b15: {
								v70 = v69;
								v71 = and_r(v45, v70);
								v72 = any(&v71);
								if v72 {
									v74 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v18, v33);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v71, 80);
									v77 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, v50, v33, splat(4u32 as u32));
									v79 = bsl_r(v71, eq64(v77, a5), v69);
									v82 = v79;
									break 'b15;
								} else {
									v82 = v69;
									break 'b15;
								}
							}
							'b18: {
								v83 = v82;
								v84 = and_r(v45, v83);
								v85 = any(&v84);
								if v85 {
									v87 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v18, v33);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v50, v33, splat(5u32 as u32));
									v92 = bsl_r(v84, (lo::<1, 2>(v90)), v34);
									v93 = orr_r(v35, v84);
									(v96, v97) = (v93, v92);
									break 'b18;
								} else {
									(v96, v97) = (v35, v34);
									break 'b18;
								}
							}
							v98 = bic_r(v45, v96);
							v99 = any(&v98);
							if v99 {
								v101 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v98, v22);
								v102 = bsl_r(v98, v101, v33);
								(v32, v33, v34, v35) = (v98, v102, v97, v96);
								continue 'l4;
							} else {
								(v38, v39) = (v96, v97);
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

/// `k0_is_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c00c02a0d44c4e7(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: i64;
	let mut v24: bool;
	let mut v15: u32;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v26: i64;
	let mut v27: i64;
	let mut v28: bool;
	'b3: {
		v2 = k;
		v10 = a0.wrapping_add(224u64);
		v11 = (((v10 as u64)) as *const i64).read_unaligned();
		if ((v11 == (0i64 as i64))) {
			v24 = false;
			break 'b3;
		} else {
			v15 = i473f7d5814ba66f4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1);
			if ((((v15 & 65535u32)) != 18u32)) {
				v24 = false;
				break 'b3;
			} else {
				v20 = i9ea6820b1d748419(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1, 2u32);
				v21 = (words1(v20)[first(&v2) & 7] as u32);
				v22 = (v21 != 4294967295u32);
				if v22 {
					v26 = i5a5630ee7377277d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, v21);
					v27 = (((v10 as u64)) as *const i64).read_unaligned();
					v28 = (v26 == v27);
					v24 = v28;
					break 'b3;
				} else {
					v24 = v22;
					break 'b3;
				}
			}
		}
	}
	return v24;
}

