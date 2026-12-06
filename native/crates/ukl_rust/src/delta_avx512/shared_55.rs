//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae60c3ac49dce442(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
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
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v177: R<2>;
	let mut v679: u64;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v300: bool;
	let mut v676: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v327: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v387: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: i64;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v619: R<1>;
	let mut v620: u32;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v473: bool;
	let mut v629: u32;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: i64;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: i64;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: i64;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v646: R<2>;
	let mut v647: i64;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v663: u32;
	let mut v551: u32;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v568: R<2>;
	let mut v569: i64;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v585: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v53 = ifa443c01109bf6d5(cx, fp.wrapping_add(6144), v1, a0, a2);
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = i977ddefc54c543a0(cx, fp.wrapping_add(6144), v55, a0, a1, a2, a3);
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
				v66 = ic493714f68298c62(cx, fp.wrapping_add(7168), v63, a0, a2);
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
				v90 = i3124d70d71cb062a(cx, fp.wrapping_add(7168), v83, v87, v88, v89, a2);
				(v93, v94, v95, v96) = (v83, v90, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v97 = any(&v93);
						if v97 {
							v107 = cne_r(v94, splat(4294967295u32 as u32));
							v108 = and_r(v93, v107);
							v109 = any(&v108);
							if v109 {
								v112 = ic493714f68298c62(cx, fp.wrapping_add(7168), v108, a0, v94);
								v117 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v112, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v118 = and_r(v108, v117);
								v120 = ceq_r(v95, splat(0u32 as u32));
								v121 = bic_r(v118, v120);
								v123 = bsl_r(v118, bsl_r(v121, v96, v94), v96);
								v125 = bsl_r(v118, add_r(v95, splat(1u32 as u32)), v95);
								v126 = bic_r(v108, v81);
								v127 = any(&v126);
								if v127 {
									v130 = i74ee536371cbc21c(cx, fp.wrapping_add(6144), v126, a0, a2, v94);
									(v93, v94, v95, v96) = (v126, v130, v125, v123);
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
							v134 = bsl_r(v103, splat(5u32 as u32), v82);
							v135 = orr_r(v81, v103);
							(v138, v139) = (v135, v134);
							break 'b22;
						} else {
							(v138, v139) = (v81, v82);
							break 'b22;
						}
					}
					v140 = bic_r(v83, v138);
					v141 = any(&v140);
					if v141 {
						'b27: {
							v143 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v140, a0, v100, 29u32);
							v145 = cne_r(v143, splat(4294967295u32 as u32));
							v146 = and_r(v140, v145);
							v147 = any(&v146);
							if v147 {
								sta_u32(a3, v146, v100);
								v151 = bsl_r(v146, splat(6u32 as u32), v139);
								v152 = orr_r(v138, v146);
								(v155, v156) = (v152, v151);
								break 'b27;
							} else {
								(v155, v156) = (v138, v139);
								break 'b27;
							}
						}
						v157 = bic_r(v140, v155);
						v158 = any(&v157);
						if v158 {
							'b32: {
								v160 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v157, a0, a2, 28u32);
								v162 = cne_r(v160, splat(4294967295u32 as u32));
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									sta_u32(a3, v163, a2);
									v168 = bsl_r(v163, splat(7u32 as u32), v156);
									v169 = orr_r(v155, v163);
									(v172, v173) = (v169, v168);
									break 'b32;
								} else {
									(v172, v173) = (v155, v156);
									break 'b32;
								}
							}
							v174 = bic_r(v157, v172);
							v175 = any(&v174);
							if v175 {
								v177 = fla((fp as u64).wrapping_add(1792), 4);
								v679 = (fp as u64).wrapping_add(1792);
								v178 = i404e1ec9090d9f7d(cx, fp.wrapping_add(6144), v174, a0, v100, v679, a3);
								v180 = cne_r(v178, splat(4294967295u32 as u32));
								v181 = and_r(v174, v180);
								v182 = bsl_r(v181, v178, v173);
								v183 = orr_r(v172, v181);
								v184 = bic_r(v174, v183);
								v185 = any(&v184);
								if v185 {
									'b39: {
										v188 = add64(a0, splat64(176u64 as u64));
										v189 = lda_u64(v188, v184);
										v190 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v191 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										ica9387792adab927(cx, fp.wrapping_add(6144), v184, a1, 0u32, v189, v190, v191, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v193 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v184, a0, v100, 30u32);
										v195 = cne_r(v193, splat(4294967295u32 as u32));
										v196 = and_r(v184, v195);
										v197 = any(&v196);
										if v197 {
											v200 = i4be1c685a37540c9(cx, fp.wrapping_add(6144), v196, a0, a1, a2, splat((-1i64 as i32) as u32), v193, a3);
											v202 = cne_r(v200, splat(4294967295u32 as u32));
											v203 = and_r(v196, v202);
											v204 = bsl_r(v203, v200, v182);
											v205 = orr_r(v183, v203);
											(v208, v209) = (v205, v204);
											break 'b39;
										} else {
											(v208, v209) = (v183, v182);
											break 'b39;
										}
									}
									v210 = bic_r(v184, v208);
									v211 = any(&v210);
									if v211 {
										v213 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v210, a0, a2, 27u32);
										v215 = ceq_r(v213, splat(4294967295u32 as u32));
										v216 = and_r(v210, v215);
										v217 = bsl_r(v216, splat(4294967295u32 as u32), v209);
										v218 = orr_r(v208, v216);
										v219 = bic_r(v210, v218);
										v220 = any(&v219);
										if v220 {
											'b46: {
												v223 = ic493714f68298c62(cx, fp.wrapping_add(7168), v219, a0, v213);
												v226 = cne_r(and_r(v223, splat(65535u32 as u32)), splat(23u32 as u32));
												v227 = and_r(v219, v226);
												v228 = any(&v227);
												if v228 {
													sta_u32(a3, v227, v213);
													v232 = bsl_r(v227, splat(8u32 as u32), v217);
													v233 = orr_r(v218, v227);
													(v236, v237) = (v233, v232);
													break 'b46;
												} else {
													(v236, v237) = (v218, v217);
													break 'b46;
												}
											}
											v238 = bic_r(v219, v236);
											v239 = any(&v238);
											if v239 {
												v241 = lda_u64(v86, v238);
												v242 = lda_u64(v86, v238);
												v243 = i3124d70d71cb062a(cx, fp.wrapping_add(7168), v238, v241, v88, v242, v213);
												(v246, v247, v248, v249, v250) = (v238, v243, v236, splat((0i64 as i32) as u32), v237);
												'l49: loop {
													'b54: {
														v251 = any(&v246);
														if v251 {
															v259 = cne_r(v247, splat(4294967295u32 as u32));
															v260 = and_r(v246, v259);
															v261 = any(&v260);
															if v261 {
																'b59: {
																	v264 = i709a6b4c62ad10b0(cx, fp.wrapping_add(6144), v260, a0, v247);
																	v266 = ceq_r(v264, R([vdupq_n_u32(0); 1]));
																	v267 = and_r(v260, v266);
																	v268 = bic_r(v260, v267);
																	v269 = bic_r(v268, v248);
																	v270 = any(&v269);
																	if v270 {
																		'b60: {
																			v273 = ic493714f68298c62(cx, fp.wrapping_add(7168), v269, a0, v247);
																			v274 = and_r(v273, splat(65535u32 as u32));
																			v276 = ceq_r(v274, splat(25u32 as u32));
																			v277 = and_r(v269, v276);
																			v278 = bic_r(v269, v276);
																			v279 = any(&v277);
																			if v279 {
																				v289 = lda_u64(add64(a0, splat64(184u64 as u64)), v277);
																				v290 = i0d0d4475690c0987(cx, fp.wrapping_add(6144), v277, a0, a1, a2, v249, v289, v247, a3);
																				v292 = cne_r(v290, splat(4294967295u32 as u32));
																				v293 = and_r(v277, v292);
																				v294 = bsl_r(v293, v290, v250);
																				v295 = orr_r(v248, v293);
																				(v298, v299) = (v294, v295);
																				break 'b60;
																			} else {
																				(v298, v299) = (v250, v248);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v300 = any(&v278);
																			if v300 {
																				'b70: {
																					v303 = ceq_r(v274, splat(26u32 as u32));
																					v304 = and_r(v278, v303);
																					v305 = bic_r(v278, v303);
																					v306 = any(&v304);
																					if v306 {
																						'b71: {
																							v318 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v304, a0, v247, 33u32);
																							v320 = ceq_r(v318, splat(4294967295u32 as u32));
																							v321 = and_r(v304, v320);
																							v322 = any(&v321);
																							if v322 {
																								sta_u32(a3, v321, v247);
																								v330 = bsl_r(v321, splat(9u32 as u32), v298);
																								v331 = orr_r(v299, v321);
																								(v334, v335) = (v331, v330);
																								break 'b71;
																							} else {
																								(v334, v335) = (v299, v298);
																								break 'b71;
																							}
																						}
																						v336 = bic_r(v304, v267);
																						v337 = bic_r(v336, v334);
																						v338 = any(&v337);
																						if v338 {
																							'b83: {
																								v340 = ic493714f68298c62(cx, fp.wrapping_add(7168), v337, a0, v318);
																								v343 = cne_r(and_r(v340, splat(65535u32 as u32)), splat(25u32 as u32));
																								v344 = and_r(v337, v343);
																								v345 = any(&v344);
																								if v345 {
																									sta_u32(a3, v344, v318);
																									v349 = bsl_r(v344, splat(10u32 as u32), v335);
																									v350 = orr_r(v334, v344);
																									(v353, v354) = (v350, v349);
																									break 'b83;
																								} else {
																									(v353, v354) = (v334, v335);
																									break 'b83;
																								}
																							}
																							v355 = bic_r(v337, v267);
																							v356 = bic_r(v355, v353);
																							v357 = any(&v356);
																							if v357 {
																								v360 = lda_u64(add64(a0, splat64(192u64 as u64)), v356);
																								v361 = i0d0d4475690c0987(cx, fp.wrapping_add(6144), v356, a0, a1, a2, v249, v360, v318, a3);
																								v363 = cne_r(v361, splat(4294967295u32 as u32));
																								v364 = and_r(v356, v363);
																								v365 = bsl_r(v364, v361, v354);
																								v366 = orr_r(v353, v364);
																								(v325, v326) = (v365, v366);
																								break 'b70;
																							} else {
																								(v325, v326) = (v354, v353);
																								break 'b70;
																							}
																						} else {
																							(v325, v326) = (v335, v334);
																							break 'b70;
																						}
																					} else {
																						(v325, v326) = (v298, v299);
																						break 'b70;
																					}
																				}
																				v327 = any(&v305);
																				if v327 {
																					'b82: {
																						v370 = ceq_r(v274, splat(27u32 as u32));
																						v371 = and_r(v305, v370);
																						v372 = bic_r(v305, v370);
																						v373 = any(&v371);
																						if v373 {
																							'b84: {
																								v376 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v371, a0, v247, 35u32);
																								v378 = ceq_r(v376, splat(4294967295u32 as u32));
																								v379 = and_r(v371, v378);
																								v380 = any(&v379);
																								if v380 {
																									sta_u32(a3, v379, v247);
																									v390 = bsl_r(v379, splat(11u32 as u32), v325);
																									v391 = orr_r(v326, v379);
																									(v394, v395) = (v391, v390);
																									break 'b84;
																								} else {
																									(v394, v395) = (v326, v325);
																									break 'b84;
																								}
																							}
																							v396 = bic_r(v371, v267);
																							v397 = bic_r(v396, v394);
																							v398 = any(&v397);
																							if v398 {
																								'b93: {
																									v400 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v397, a0, v247, 36u32);
																									v402 = ceq_r(v400, splat(4294967295u32 as u32));
																									v403 = bic_r(v397, v402);
																									v404 = any(&v403);
																									if v404 {
																										v407 = ic493714f68298c62(cx, fp.wrapping_add(7168), v403, a0, v400);
																										v409 = bsl_r(v403, and_r(v407, splat(65535u32 as u32)), splat(0u32 as u32));
																										v412 = v409;
																										break 'b93;
																									} else {
																										v412 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v413 = ceq_r(v412, splat(31u32 as u32));
																									v415 = orr_r(v413, ceq_r(v412, splat(32u32 as u32)));
																									v416 = v415;
																									v417 = and_r(v397, v416);
																									v418 = any(&v417);
																									if v418 {
																										v420 = ie40f73ccac6ab2b2(cx, fp.wrapping_add(6144), v417, a0, v376);
																										v422 = lda_u64(add64(a0, splat64(216u64 as u64)), v417);
																										v424 = bsl_r(v417, eq64(v420, v422), v415);
																										v427 = v424;
																										break 'b96;
																									} else {
																										v427 = v415;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v428 = v427;
																									v429 = and_r(v397, v428);
																									v430 = any(&v429);
																									if v430 {
																										'b102: {
																											v432 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v429, a0, v247, 34u32);
																											v434 = ceq_r(v432, splat(4294967295u32 as u32));
																											v435 = and_r(v429, v434);
																											v436 = any(&v435);
																											if v436 {
																												sta_u32(a3, v435, v247);
																												v448 = bsl_r(v435, splat(12u32 as u32), v395);
																												v449 = orr_r(v394, v435);
																												(v452, v453) = (v449, v448);
																												break 'b102;
																											} else {
																												(v452, v453) = (v394, v395);
																												break 'b102;
																											}
																										}
																										v454 = bic_r(v429, v267);
																										v455 = bic_r(v454, v452);
																										v456 = any(&v455);
																										if v456 {
																											'b114: {
																												v458 = v413;
																												v459 = and_r(v455, v458);
																												v460 = bic_r(v455, v458);
																												v461 = any(&v459);
																												if v461 {
																													'b117: {
																														v464 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v459, a0, v400, 39u32);
																														v466 = ceq_r(v464, splat(4294967295u32 as u32));
																														v467 = and_r(v459, v466);
																														v468 = any(&v467);
																														if v468 {
																															sta_u32(a3, v467, v400);
																															v476 = bsl_r(v467, splat(16u32 as u32), v453);
																															v477 = orr_r(v452, v467);
																															(v480, v481) = (v477, v476);
																															break 'b117;
																														} else {
																															(v480, v481) = (v452, v453);
																															break 'b117;
																														}
																													}
																													v482 = bic_r(v459, v267);
																													v483 = bic_r(v482, v480);
																													v484 = any(&v483);
																													if v484 {
																														v486 = lda_u64(v188, v483);
																														v487 = sx64(v249);
																														v488 = ((-1i64 as i32) as i64);
																														v490 = lda_u64(add64(a0, splat64(208u64 as u64)), v483);
																														v491 = ie40f73ccac6ab2b2(cx, fp.wrapping_add(6144), v483, a0, v464);
																														ica9387792adab927(cx, fp.wrapping_add(6144), v483, a1, 1u32, v486, v190, v487, splat64(v488 as u64), v490, v491);
																														v493 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v483, a0, v400, 30u32);
																														v495 = cne_r(v493, splat(4294967295u32 as u32));
																														v496 = and_r(v483, v495);
																														v497 = any(&v496);
																														if v497 {
																															v500 = i4be1c685a37540c9(cx, fp.wrapping_add(6144), v496, a0, a1, a2, v249, v493, a3);
																															v502 = cne_r(v500, splat(4294967295u32 as u32));
																															v503 = and_r(v496, v502);
																															v504 = bsl_r(v503, v500, v481);
																															v505 = orr_r(v480, v503);
																															(v471, v472) = (v504, v505);
																															break 'b114;
																														} else {
																															(v471, v472) = (v481, v480);
																															break 'b114;
																														}
																													} else {
																														(v471, v472) = (v481, v480);
																														break 'b114;
																													}
																												} else {
																													(v471, v472) = (v453, v452);
																													break 'b114;
																												}
																											}
																											'b125: {
																												v473 = any(&v460);
																												if v473 {
																													'b130: {
																														v508 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v460, a0, v400, 35u32);
																														v510 = ceq_r(v508, splat(4294967295u32 as u32));
																														v511 = and_r(v460, v510);
																														v512 = any(&v511);
																														if v512 {
																															sta_u32(a3, v511, v400);
																															v522 = bsl_r(v511, splat(17u32 as u32), v471);
																															v523 = orr_r(v472, v511);
																															(v526, v527) = (v523, v522);
																															break 'b130;
																														} else {
																															(v526, v527) = (v472, v471);
																															break 'b130;
																														}
																													}
																													v528 = bic_r(v460, v267);
																													v529 = bic_r(v528, v526);
																													v530 = any(&v529);
																													if v530 {
																														v532 = lda_u64(v188, v529);
																														v533 = sx64(v249);
																														v534 = ((-1i64 as i32) as i64);
																														v536 = lda_u64(add64(a0, splat64(208u64 as u64)), v529);
																														v537 = ie40f73ccac6ab2b2(cx, fp.wrapping_add(6144), v529, a0, v508);
																														ica9387792adab927(cx, fp.wrapping_add(6144), v529, a1, 1u32, v532, v190, v533, splat64(v534 as u64), v536, v537);
																														if v530 {
																															(v541, v542, v543, v544) = (v529, 0u32, v527, v526);
																															'l141: loop {
																																'b148: {
																																	if ((v542 == 0u32)) {
																																		v551 = 34u32;
																																		break 'b148;
																																	} else {
																																		v551 = 36u32;
																																		break 'b148;
																																	}
																																}
																																'b153: {
																																	v552 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v541, a0, v400, v551);
																																	v554 = ceq_r(v552, splat(4294967295u32 as u32));
																																	v555 = and_r(v541, v554);
																																	v556 = any(&v555);
																																	if v556 {
																																		sta_u32(a3, v555, v400);
																																		v559 = bsl_r(v555, splat(18u32 as u32), v543);
																																		v560 = orr_r(v544, v555);
																																		(v563, v564) = (v560, v559);
																																		break 'b153;
																																	} else {
																																		(v563, v564) = (v544, v543);
																																		break 'b153;
																																	}
																																}
																																'b156: {
																																	v565 = bic_r(v541, v563);
																																	v566 = any(&v565);
																																	if v566 {
																																		v568 = lda_u64(v188, v565);
																																		v569 = (v542 as i64);
																																		ica9387792adab927(cx, fp.wrapping_add(6144), v565, a1, 2u32, v568, v190, v533, splat64(v534 as u64), splat64(v569 as u64), cat_w(v552, R([vdupq_n_u32(0); 1])));
																																		v572 = iaa18c7747102bbe3(cx, fp.wrapping_add(6144), v565, a0, a1, v552, a3);
																																		v574 = cne_r(v572, splat(4294967295u32 as u32));
																																		v575 = and_r(v565, v574);
																																		v576 = bsl_r(v575, v572, v564);
																																		v577 = orr_r(v563, v575);
																																		(v580, v581) = (v577, v576);
																																		break 'b156;
																																	} else {
																																		(v580, v581) = (v563, v564);
																																		break 'b156;
																																	}
																																}
																																v582 = bic_r(v541, v580);
																																v583 = any(&v582);
																																if v583 {
																																	v585 = v542.wrapping_add(1u32);
																																	if v583 {
																																		if ((v585 < 2u32)) {
																																			(v541, v542, v543, v544) = (v582, v585, v581, v580);
																																			continue 'l141;
																																		} else {
																																			(v515, v516) = (v580, v581);
																																			break 'b125;
																																		}
																																	} else {
																																		(v515, v516) = (v580, v581);
																																		break 'b125;
																																	}
																																} else {
																																	(v515, v516) = (v580, v581);
																																	break 'b125;
																																}
																															}
																														} else {
																															(v515, v516) = (v526, v527);
																															break 'b125;
																														}
																													} else {
																														(v515, v516) = (v526, v527);
																														break 'b125;
																													}
																												} else {
																													(v515, v516) = (v472, v471);
																													break 'b125;
																												}
																											}
																											v517 = bic_r(v455, v267);
																											v518 = bic_r(v517, v515);
																											v519 = any(&v518);
																											if v519 {
																												v593 = lda_u64(v188, v518);
																												v594 = sx64(v249);
																												v595 = ((-1i64 as i32) as i64);
																												ica9387792adab927(cx, fp.wrapping_add(6144), v518, a1, 2u32, v593, v190, v594, splat64(v595 as u64), splat64(v595 as u64), cat_w(v432, R([vdupq_n_u32(0); 1])));
																												v598 = iaa18c7747102bbe3(cx, fp.wrapping_add(6144), v518, a0, a1, v432, a3);
																												v600 = cne_r(v598, splat(4294967295u32 as u32));
																												v601 = and_r(v518, v600);
																												v602 = bsl_r(v601, v598, v516);
																												v603 = orr_r(v515, v601);
																												v604 = bic_r(v518, v603);
																												v606 = bsl_r(v604, add_r(v249, splat((1i64 as i32) as u32)), v249);
																												v607 = orr_r(v267, v604);
																												(v439, v440, v441, v442) = (v607, v603, v606, v602);
																												break 'b101;
																											} else {
																												(v439, v440, v441, v442) = (v267, v515, v249, v516);
																												break 'b101;
																											}
																										} else {
																											(v439, v440, v441, v442) = (v267, v452, v249, v453);
																											break 'b101;
																										}
																									} else {
																										(v439, v440, v441, v442) = (v267, v394, v249, v395);
																										break 'b101;
																									}
																								}
																								v443 = bic_r(v397, v439);
																								v444 = bic_r(v443, v440);
																								v445 = any(&v444);
																								if v445 {
																									v610 = lda_u64(v188, v444);
																									v611 = sx64(v441);
																									v612 = ((-1i64 as i32) as i64);
																									v614 = lda_u64(add64(a0, splat64(200u64 as u64)), v444);
																									v615 = ie40f73ccac6ab2b2(cx, fp.wrapping_add(6144), v444, a0, v376);
																									ica9387792adab927(cx, fp.wrapping_add(6144), v444, a1, 1u32, v610, v190, v611, splat64(v612 as u64), v614, v615);
																									if v445 {
																										(v619, v620, v621, v622) = (v444, 0u32, v442, v440);
																										'l111: loop {
																											'b120: {
																												if ((v620 == 0u32)) {
																													v629 = 34u32;
																													break 'b120;
																												} else {
																													v629 = 36u32;
																													break 'b120;
																												}
																											}
																											'b133: {
																												v630 = i76fe3289e645691d(cx, fp.wrapping_add(6144), v619, a0, v247, v629);
																												v632 = ceq_r(v630, splat(4294967295u32 as u32));
																												v633 = and_r(v619, v632);
																												v634 = any(&v633);
																												if v634 {
																													sta_u32(a3, v633, v247);
																													v637 = bsl_r(v633, splat(12u32 as u32), v621);
																													v638 = orr_r(v622, v633);
																													(v641, v642) = (v638, v637);
																													break 'b133;
																												} else {
																													(v641, v642) = (v622, v621);
																													break 'b133;
																												}
																											}
																											'b140: {
																												v643 = bic_r(v619, v641);
																												v644 = any(&v643);
																												if v644 {
																													v646 = lda_u64(v188, v643);
																													v647 = (v620 as i64);
																													ica9387792adab927(cx, fp.wrapping_add(6144), v643, a1, 2u32, v646, v190, v611, splat64(v612 as u64), splat64(v647 as u64), cat_w(v630, R([vdupq_n_u32(0); 1])));
																													v650 = iaa18c7747102bbe3(cx, fp.wrapping_add(6144), v643, a0, a1, v630, a3);
																													v652 = cne_r(v650, splat(4294967295u32 as u32));
																													v653 = and_r(v643, v652);
																													v654 = bsl_r(v653, v650, v642);
																													v655 = orr_r(v641, v653);
																													(v658, v659) = (v655, v654);
																													break 'b140;
																												} else {
																													(v658, v659) = (v641, v642);
																													break 'b140;
																												}
																											}
																											v660 = bic_r(v619, v658);
																											v661 = any(&v660);
																											if v661 {
																												v663 = v620.wrapping_add(1u32);
																												if v661 {
																													if ((v663 < 2u32)) {
																														(v619, v620, v621, v622) = (v660, v663, v659, v658);
																														continue 'l111;
																													} else {
																														(v383, v384, v385, v386) = (v439, v659, v658, v441);
																														break 'b82;
																													}
																												} else {
																													(v383, v384, v385, v386) = (v439, v659, v658, v441);
																													break 'b82;
																												}
																											} else {
																												(v383, v384, v385, v386) = (v439, v659, v658, v441);
																												break 'b82;
																											}
																										}
																									} else {
																										(v383, v384, v385, v386) = (v439, v442, v440, v441);
																										break 'b82;
																									}
																								} else {
																									(v383, v384, v385, v386) = (v439, v442, v440, v441);
																									break 'b82;
																								}
																							} else {
																								(v383, v384, v385, v386) = (v267, v395, v394, v249);
																								break 'b82;
																							}
																						} else {
																							(v383, v384, v385, v386) = (v267, v325, v326, v249);
																							break 'b82;
																						}
																					}
																					v387 = any(&v372);
																					if v387 {
																						sta_u32(a3, v372, v247);
																						v672 = bsl_r(v372, splat(13u32 as u32), v384);
																						v673 = orr_r(v385, v372);
																						(v309, v310, v311, v312) = (v383, v673, v386, v672);
																						break 'b67;
																					} else {
																						(v309, v310, v311, v312) = (v383, v385, v386, v384);
																						break 'b67;
																					}
																				} else {
																					(v309, v310, v311, v312) = (v267, v326, v249, v325);
																					break 'b67;
																				}
																			} else {
																				(v309, v310, v311, v312) = (v267, v299, v249, v298);
																				break 'b67;
																			}
																		}
																		v313 = bic_r(v269, v309);
																		v314 = bic_r(v313, v310);
																		v316 = bsl_r(v314, add_r(v311, splat((1i64 as i32) as u32)), v311);
																		(v282, v283, v284) = (v310, v316, v312);
																		break 'b59;
																	} else {
																		(v282, v283, v284) = (v248, v249, v250);
																		break 'b59;
																	}
																}
																v285 = bic_r(v260, v282);
																v286 = any(&v285);
																if v286 {
																	v676 = i74ee536371cbc21c(cx, fp.wrapping_add(6144), v285, a0, v213, v247);
																	(v246, v247, v248, v249, v250) = (v285, v676, v282, v283, v284);
																	continue 'l49;
																} else {
																	(v253, v254) = (v282, v284);
																	break 'b54;
																}
															} else {
																(v253, v254) = (v248, v250);
																break 'b54;
															}
														} else {
															(v253, v254) = (v248, v250);
															break 'b54;
														}
													}
													v255 = bic_r(v238, v253);
													v256 = bsl_r(v255, splat(4294967295u32 as u32), v254);
													v74 = v256;
													break 'b8;
												}
											} else {
												v74 = v237;
												break 'b8;
											}
										} else {
											v74 = v217;
											break 'b8;
										}
									} else {
										v74 = v209;
										break 'b8;
									}
								} else {
									v74 = v182;
									break 'b8;
								}
							} else {
								v74 = v173;
								break 'b8;
							}
						} else {
							v74 = v156;
							break 'b8;
						}
					} else {
						v74 = v139;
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

/// `scan_gather`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae6d63a0aa856bc6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ibb438b97890e7776(cx, fp.wrapping_add(5120), v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((fp as u64).wrapping_add(3840), 8);
					i94594d00166cdb52(cx, fp.wrapping_add(5120), v2, v69, a6, a7, a8);
					v72 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(3840), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v40, v85, v81); for r in 0..1 { scatter_u32((0u64.wrapping_add((a5 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = i4374342fc72ace2b(cx, fp.wrapping_add(5120), v2, bsl_r(v97, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `sk_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae79ef9d6bc7433f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v8: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = ie11870f86d103bca(cx, fp.wrapping_add(2048), v36, cat_w(a1, R([vdupq_n_u32(0); 1])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae8ff0454dfe642b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic6f1742b7c5fe169(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae9ebdb38064fd7e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v12: R<1>;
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
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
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
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v153: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v170: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v190: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v207: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v227: u32;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v244: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v264: u32;
	let mut v270: u32;
	let mut v271: u64;
	let mut v273: u32;
	let mut v274: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v301: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v332: R<1>;
	let mut v338: u32;
	let mut v344: u32;
	let mut v345: u64;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<1>;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v392: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v398: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v12);
	v65 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = if762121b01fc084b(cx, fp.wrapping_add(20480), v12, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v12, v68);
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
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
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
						v123 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v111, v62, v122);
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
						v141 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v136, v62, v140);
						v142 = (((v139 as u64)) as *const u32).read_unaligned();
						v143 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v136, v62, v142);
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
						v160 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v111, v62, v159);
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
						v178 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v173, v62, v177);
						v179 = (((v176 as u64)) as *const u32).read_unaligned();
						v180 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v173, v62, v179);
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
						v197 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v111, v62, v196);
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
						v215 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v210, v62, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v210, v62, v216);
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
						v234 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v111, v62, v233);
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
						v252 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v247, v62, v251);
						v253 = (((v250 as u64)) as *const u32).read_unaligned();
						v254 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v247, v62, v253);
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
						v271 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v111, v62, v270);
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
						v289 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v284, v62, v288);
						v290 = (((v287 as u64)) as *const u32).read_unaligned();
						v291 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v284, v62, v290);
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
						v308 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v111, v62, v307);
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
						v326 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v321, v62, v325);
						v327 = (((v324 as u64)) as *const u32).read_unaligned();
						v328 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v321, v62, v327);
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
						v345 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v111, v62, v344);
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
						v363 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v358, v62, v362);
						v364 = (((v361 as u64)) as *const u32).read_unaligned();
						v365 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v358, v62, v364);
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
						v382 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v111, v62, v381);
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
					v400 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v395, v62, v399);
					v401 = (((v398 as u64)) as *const u32).read_unaligned();
					v402 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v395, v62, v401);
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

/// `cache_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaebbcc477d1c5a94(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v61: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v90: u32;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v61 = v34.wrapping_add(1u32);
				if v48 {
					if ((v61 < 4u32)) {
						v34 = v61;
						continue 'l4;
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
		'b15: {
			v50 = (((v40 as u64)) as *const u32).read_unaligned();
			v51 = ib3c26e12373f72f8(cx, fp.wrapping_add(2560), v4, v50, v32, v35);
			v52 = v25.wrapping_sub(1u32);
			v53 = (v51 & v52);
			v58 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v53)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 != 0u32)) {
				v69 = v53;
				'l14: loop {
					v71 = (v69.wrapping_add(1u32) & v52);
					if v48 {
						v90 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v71)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v90 != 0u32)) {
							v69 = v71;
							continue 'l14;
						} else {
							v73 = v71;
							break 'b15;
						}
					} else {
						v73 = v71;
						break 'b15;
					}
				}
			} else {
				v73 = v53;
				break 'b15;
			}
		}
		(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v73)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
		v79 = a0.wrapping_add(368u64);
		v80 = (((v79 as u64)) as *const u64).read_unaligned();
		(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_add(1u64));
		return ;
	}
}

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf2c06c983232abd(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	if0abbf4e8cf19c33(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `intern_made_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf4b99f2954d21a0(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i328004bd387bf448(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `house_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf7c4e784e277447(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i328004bd387bf448(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = ic0d09f4e5a4ecae3(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafc715346817c3a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		i83b2c977c46472b0(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false);
		v19 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = ifb8ac3a607b61b54(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(39936), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = ifb8ac3a607b61b54(cx, fp.wrapping_add(39936), v2, a0, v35);
		v37 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (fp as u64).wrapping_add(25600);
				ibb56d6f62e042d1f(cx, fp.wrapping_add(39936), v2, v16);
				v51 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32512);
				ibb56d6f62e042d1f(cx, fp.wrapping_add(39936), v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i224c20f21a38bc26(cx, fp.wrapping_add(39936), v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0527b15e6659880(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib3e9fb1094e4c4cd(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib05b3b4e786593da(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v24: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u32;
	let mut v37: bool;
	'b4: {
		v2 = k;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, a2, 1u32);
			'l3: loop {
				v15 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10752), v2, a0, v12);
				v17 = (((v15.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
				v19 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v20 = v17.wrapping_add(v19);
				if ((v13 <= v20.checked_div(2u32).unwrap_or(0))) {
					v24 = v14;
					break 'b4;
				} else {
					v29 = v13.wrapping_add(v20);
					v30 = v14.wrapping_add(1u32);
					v31 = (fp as u64).wrapping_add(7424);
					i751108fbacea0a97(cx, fp.wrapping_add(10752), v2, a0, v12);
					v33 = (fp as u64).wrapping_add(19456);
					core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 80);
					v36 = (((v31.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v37 = any(&v2);
					if v37 {
						if ((v36 != 4294967295u32)) {
							(v12, v13, v14) = (v36, v29, v30);
							continue 'l3;
						} else {
							v24 = v30;
							break 'b4;
						}
					} else {
						v24 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v24 = 1u32;
			break 'b4;
		}
	}
	return v24;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib066ee683a53d67d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v25);
	v27 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v27, 1, v0, splat(a3 as u32));
	return ;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib14136b67e61019e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v25 = (fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	v27 = v25.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v27 as u64) as *mut u8, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), [(v25.wrapping_add(0u64) as u64); 16], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), [(v27 as u64); 16], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a11 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib169f41e2d5d5c84(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	icc2581933a4a590f(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib19015367d6065d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) {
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
		v9 = i7293aecac53c74eb(cx, fp.wrapping_add(2048), v2, v7, a1);
		v10 = fla((fp as u64).wrapping_add(1280), 4);
		zrow((fp as u64).wrapping_add(1280), &v2, 8);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v13 = fla((fp as u64).wrapping_add(1408), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ia3d703921c6b9988(cx, fp.wrapping_add(2048), v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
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
			v32 = ia3d703921c6b9988(cx, fp.wrapping_add(2048), v29, v8, v9);
			{ let v = (lo::<1, 2>(v32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v29, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v36 = ia3d703921c6b9988(cx, fp.wrapping_add(2048), v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let v = (lo::<1, 2>(v36)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v29, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((fp as u64).wrapping_add(1536), 4);
	cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1c51f870bc6cdb9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

