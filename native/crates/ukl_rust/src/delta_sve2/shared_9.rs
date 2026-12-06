//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2291d1e8153673df(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v177: R<4>;
	let mut v679: u64;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v300: bool;
	let mut v676: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v327: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v387: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v420: R<4>;
	let mut v422: R<4>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v610: R<4>;
	let mut v611: R<4>;
	let mut v612: i64;
	let mut v614: R<4>;
	let mut v615: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v619: R<2>;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v473: bool;
	let mut v629: u32;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: i64;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v593: R<4>;
	let mut v594: R<4>;
	let mut v595: i64;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: i64;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v646: R<4>;
	let mut v647: i64;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v663: u32;
	let mut v551: u32;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v568: R<4>;
	let mut v569: i64;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v585: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v53 = i9eea52957e83fda6(cx, fp.wrapping_add(6144), v1, a0, a2);
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = if7cc2386fa9fc88f(cx, fp.wrapping_add(6144), v55, a0, a1, a2, a3);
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
				v66 = i81ca846644698d1c(cx, fp.wrapping_add(7168), v63, a0, a2);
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
				v90 = i1a7723451497073f(cx, fp.wrapping_add(7168), v83, v87, v88, v89, a2);
				(v93, v94, v95, v96) = (v83, v90, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v97 = any(&v93);
						if v97 {
							v107 = cne_r(v94, splat(4294967295u32 as u32));
							v108 = and_r(v93, v107);
							v109 = any(&v108);
							if v109 {
								v112 = i81ca846644698d1c(cx, fp.wrapping_add(7168), v108, a0, v94);
								v117 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v112, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v118 = and_r(v108, v117);
								v120 = ceq_r(v95, splat(0u32 as u32));
								v121 = bic_r(v118, v120);
								v123 = bsl_r(v118, bsl_r(v121, v96, v94), v96);
								v125 = bsl_r(v118, add_r(v95, splat(1u32 as u32)), v95);
								v126 = bic_r(v108, v81);
								v127 = any(&v126);
								if v127 {
									v130 = id68f6be0c4acbf8a(cx, fp.wrapping_add(6144), v126, a0, a2, v94);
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
							v143 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v140, a0, v100, 29u32);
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
								v160 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v157, a0, a2, 28u32);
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
								v178 = i4d535b7782443bf2(cx, fp.wrapping_add(6144), v174, a0, v100, v679, a3);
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
										v190 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v191 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										idad283283d7ef2aa(cx, fp.wrapping_add(6144), v184, a1, 0u32, v189, v190, v191, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v193 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v184, a0, v100, 30u32);
										v195 = cne_r(v193, splat(4294967295u32 as u32));
										v196 = and_r(v184, v195);
										v197 = any(&v196);
										if v197 {
											v200 = i0069be25a49dbb61(cx, fp.wrapping_add(6144), v196, a0, a1, a2, splat((-1i64 as i32) as u32), v193, a3);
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
										v213 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v210, a0, a2, 27u32);
										v215 = ceq_r(v213, splat(4294967295u32 as u32));
										v216 = and_r(v210, v215);
										v217 = bsl_r(v216, splat(4294967295u32 as u32), v209);
										v218 = orr_r(v208, v216);
										v219 = bic_r(v210, v218);
										v220 = any(&v219);
										if v220 {
											'b46: {
												v223 = i81ca846644698d1c(cx, fp.wrapping_add(7168), v219, a0, v213);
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
												v243 = i1a7723451497073f(cx, fp.wrapping_add(7168), v238, v241, v88, v242, v213);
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
																	v264 = i1c7ba23c74688626(cx, fp.wrapping_add(6144), v260, a0, v247);
																	v266 = ceq_r(v264, R([vdupq_n_u32(0); 2]));
																	v267 = and_r(v260, v266);
																	v268 = bic_r(v260, v267);
																	v269 = bic_r(v268, v248);
																	v270 = any(&v269);
																	if v270 {
																		'b60: {
																			v273 = i81ca846644698d1c(cx, fp.wrapping_add(7168), v269, a0, v247);
																			v274 = and_r(v273, splat(65535u32 as u32));
																			v276 = ceq_r(v274, splat(25u32 as u32));
																			v277 = and_r(v269, v276);
																			v278 = bic_r(v269, v276);
																			v279 = any(&v277);
																			if v279 {
																				v289 = lda_u64(add64(a0, splat64(184u64 as u64)), v277);
																				v290 = i4cbf96ed1ea0ffdf(cx, fp.wrapping_add(6144), v277, a0, a1, a2, v249, v289, v247, a3);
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
																							v318 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v304, a0, v247, 33u32);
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
																								v340 = i81ca846644698d1c(cx, fp.wrapping_add(7168), v337, a0, v318);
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
																								v361 = i4cbf96ed1ea0ffdf(cx, fp.wrapping_add(6144), v356, a0, a1, a2, v249, v360, v318, a3);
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
																								v376 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v371, a0, v247, 35u32);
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
																									v400 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v397, a0, v247, 36u32);
																									v402 = ceq_r(v400, splat(4294967295u32 as u32));
																									v403 = bic_r(v397, v402);
																									v404 = any(&v403);
																									if v404 {
																										v407 = i81ca846644698d1c(cx, fp.wrapping_add(7168), v403, a0, v400);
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
																										v420 = idec09aa70d097b86(cx, fp.wrapping_add(6144), v417, a0, v376);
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
																											v432 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v429, a0, v247, 34u32);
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
																														v464 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v459, a0, v400, 39u32);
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
																														v491 = idec09aa70d097b86(cx, fp.wrapping_add(6144), v483, a0, v464);
																														idad283283d7ef2aa(cx, fp.wrapping_add(6144), v483, a1, 1u32, v486, v190, v487, splat64(v488 as u64), v490, v491);
																														v493 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v483, a0, v400, 30u32);
																														v495 = cne_r(v493, splat(4294967295u32 as u32));
																														v496 = and_r(v483, v495);
																														v497 = any(&v496);
																														if v497 {
																															v500 = i0069be25a49dbb61(cx, fp.wrapping_add(6144), v496, a0, a1, a2, v249, v493, a3);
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
																														v508 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v460, a0, v400, 35u32);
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
																														v537 = idec09aa70d097b86(cx, fp.wrapping_add(6144), v529, a0, v508);
																														idad283283d7ef2aa(cx, fp.wrapping_add(6144), v529, a1, 1u32, v532, v190, v533, splat64(v534 as u64), v536, v537);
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
																																	v552 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v541, a0, v400, v551);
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
																																		idad283283d7ef2aa(cx, fp.wrapping_add(6144), v565, a1, 2u32, v568, v190, v533, splat64(v534 as u64), splat64(v569 as u64), cat_w(v552, R([vdupq_n_u32(0); 2])));
																																		v572 = i1dedc3faad9b2bdc(cx, fp.wrapping_add(6144), v565, a0, a1, v552, a3);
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
																												idad283283d7ef2aa(cx, fp.wrapping_add(6144), v518, a1, 2u32, v593, v190, v594, splat64(v595 as u64), splat64(v595 as u64), cat_w(v432, R([vdupq_n_u32(0); 2])));
																												v598 = i1dedc3faad9b2bdc(cx, fp.wrapping_add(6144), v518, a0, a1, v432, a3);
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
																									v615 = idec09aa70d097b86(cx, fp.wrapping_add(6144), v444, a0, v376);
																									idad283283d7ef2aa(cx, fp.wrapping_add(6144), v444, a1, 1u32, v610, v190, v611, splat64(v612 as u64), v614, v615);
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
																												v630 = i3d13d8694872fe5c(cx, fp.wrapping_add(6144), v619, a0, v247, v629);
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
																													idad283283d7ef2aa(cx, fp.wrapping_add(6144), v643, a1, 2u32, v646, v190, v611, splat64(v612 as u64), splat64(v647 as u64), cat_w(v630, R([vdupq_n_u32(0); 2])));
																													v650 = i1dedc3faad9b2bdc(cx, fp.wrapping_add(6144), v643, a0, a1, v630, a3);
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
																	v676 = id68f6be0c4acbf8a(cx, fp.wrapping_add(6144), v285, a0, v213, v247);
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

/// `cand_id`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22a0de1be273cdc8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: R<4>;
	let mut v5: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	'b5: {
		v0 = k;
		v108 = fla((fp as u64).wrapping_add(0), 4);
		v109 = (fp as u64).wrapping_add(0);
		v110 = a1.wrapping_sub(v109);
		v111 = add64(v108, splat64(v110 as u64));
		v5 = 0u32;
		v12 = cne_r(ld_u8((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(640u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(v111, splat64(384u64 as u64));
			v19 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v20 = add64(v111, splat64(256u64 as u64));
			v21 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
				v37 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((fp as u64).wrapping_add(6912), 80);
									v65 = fla((fp as u64).wrapping_add(9472), 80);
									v66 = (l64(a0)[first(&v60) & 7] as u64);
									v68 = eq64(a0, splat64(v66 as u64));
									v69 = bic_r(v60, v68);
									v70 = any(&v69);
									if v70 {
										i104bff03d31c4beb(cx, fp.wrapping_add(13312), v60, a0, v45);
										v74 = fla((fp as u64).wrapping_add(22016), 80);
										cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									} else {
										ibac819690b708a79(cx, fp.wrapping_add(13312), v60, v66, v45);
										v78 = fla((fp as u64).wrapping_add(22016), 80);
										cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									}
								}
								'b17: {
									cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v60, 80);
									v83 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = ib43c08829b080cd1(cx, fp.wrapping_add(13312), v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = i8d70a44c8545816b(cx, fp.wrapping_add(13312), v88, a0, v64, v47);
										v92 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22b66dc0775517c0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v171: u32;
	let mut v174: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v7);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84) = (0u32, splat(v45 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v121 = bsl_r(v62, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v62, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v62, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v62, v113);
							if v115 {
								v141 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v145 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v145 as u64) as *mut u8, 176);
								v147 = (fp as u64).wrapping_add(34816);
								iad9e486a0ca9127d(cx, fp.wrapping_add(46592), v114, v145, v141, v144, false);
								v149 = (fp as u64).wrapping_add(66560);
								core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 216);
								v152 = (((v147.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v153 = bsl_r(v114, splat(v152 as u32), v84);
								v154 = fla((fp as u64).wrapping_add(41728), 64);
								v155 = v141.wrapping_add(4u64);
								v156 = (((v155 as u64)) as *const u32).read_unaligned();
								v157 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v114, v145, v156);
								v158 = v152;
								v159 = (fp as u64).wrapping_add(43776);
								ieb18acef1b9e67bd(cx, fp.wrapping_add(46592), v114, v157, v158);
								v161 = (fp as u64).wrapping_add(49664);
								cpy(at((fp as u64).wrapping_add(41728), iota(0), 64), [(v161 as u64); 8], &v114, 64);
								v164 = (((v155 as u64)) as *const u32).read_unaligned();
								v165 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v114, v145, v164);
								(v168, v169) = (v158, v153);
								break 'b25;
							} else {
								(v168, v169) = (v45, v84);
								break 'b25;
							}
						}
						v171 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v168 as u32)))[first(&v62) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v62, v91, v171);
						if v63 {
							v174 = v83.wrapping_add(1u32);
							if v63 {
								if ((v174 < v48)) {
									(v83, v84) = (v174, v169);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `work_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22d96c7c8f2830dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	v1 = k;
	v23 = (!63u32);
	v26 = a0.wrapping_add(((((623u32 & v23)) as u64)));
	v29 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((fp as u64).wrapping_add(3072), 64);
	stj_u64(v1, splat64(v26 as u64), |j| (((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, a1, |j| (((fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v29, |j| (((fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v33, |j| (((fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v36, |j| (((fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v39, |j| (((fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v44, |j| (((fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v47, |j| (((fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v50, |j| (((fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v53, |j| (((fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v56, |j| (((fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v61, |j| (((fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v64, |j| (((fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v67, |j| (((fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i23060b338c7e94c9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v42: bool;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v40: bool;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		iad9e486a0ca9127d(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(26112), v3, v20, v17);
		v23 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = v26.wrapping_add(12u64);
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v30 >= v17)) {
			v42 = false;
			break 'b3;
		} else {
			v34 = 16u32.wrapping_mul(v30);
			(((v29 as u64)) as *mut u32).write_unaligned(v34);
			v36 = v26.wrapping_add(16u64);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(((v37 ^ 1u32)));
			v40 = (v34 < v17);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `runs_index`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i232a440dfe0fdfd0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v186: R<2>;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v224: bool;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<4>;
	let mut v320: R<2>;
	let mut v182: u32;
	let mut v264: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: R<2>;
	let mut v298: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = (l64(a0)[first(&v18) & 7] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v18, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i9c21e54fd48442d5(cx, fp.wrapping_add(4608), v18, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v52 = and_r((lo::<2, 4>(v44)), v50);
		(v56, v57, v58, v59) = (v18, v52, splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v62 = add64(v48, mul64(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v63 = { let a = l64(v62); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v56, v65);
				v67 = any(&v66);
				if v67 {
					v70 = { let a = l64(v62); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v71 = bsl_r(v66, v70, v63);
					v73 = ceq_r(v71, splat(0u32 as u32));
					v74 = and_r(v66, v73);
					v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v58);
					v76 = orr_r(v59, v74);
					v77 = bic_r(v66, v76);
					v79 = ceq_r(v71, splat(4294967295u32 as u32));
					v80 = and_r(v77, v79);
					(v83, v84, v85, v86) = (v76, v80, v71, v75);
					break 'b6;
				} else {
					(v83, v84, v85, v86) = (v59, v22, v63, v58);
					break 'b6;
				}
			}
			'b9: {
				v87 = bic_r(v56, v83);
				v88 = bic_r(v87, v84);
				v89 = any(&v88);
				if v89 {
					v92 = ib9f2d21b0b6afccf(cx, fp.wrapping_add(4608), v88, a0, sub_r(v85, splat(1u32 as u32)), a1);
					v93 = v92;
					v94 = and_r(v88, v93);
					v95 = orr_r(v83, v94);
					v96 = bic_r(v88, v95);
					v97 = bic_r(v96, v84);
					v100 = bsl_r(v97, and_r(add_r(v57, splat(1u32 as u32)), v50), v57);
					(v103, v104) = (v95, v100);
					break 'b9;
				} else {
					(v103, v104) = (v83, v57);
					break 'b9;
				}
			}
			v105 = bic_r(v56, v103);
			v106 = any(&v105);
			if v106 {
				(v56, v57, v58, v59) = (v105, v104, v86, v103);
				continue 'l3;
			} else {
				'b15: {
					v110 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v112 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]));
					sta_u32_o(add64(a0, add64(v110, v112)), v18, v104);
					v117 = v86;
					v118 = and_r(v18, v117);
					v119 = any(&v118);
					if v119 {
						v122 = lda_u32(add64(a0, splat64(344u64 as u64)), v118);
						(v130, v131) = (v118, 0u32);
						'l14: loop {
							v132 = any(&v130);
							if v132 {
								v135 = clt_r(splat(v131 as u32), v122);
								v136 = and_r(v130, v135);
								v137 = any(&v136);
								if v137 {
									'b30: {
										v144 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v131)) as u64)) as u64)), v136);
										v146 = eq64(v144, splat64(0u64 as u64));
										v147 = and_r(v136, v146);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v152 = v144;
											v153 = add64(a0, v152);
											v154 = i76a67fe81132699f(cx, fp.wrapping_add(4608), v148, a0, a1, splat(v131 as u32));
											v164 = add64(v153, mul64(cat_w(and_r((lo::<2, 4>(shr64(mul64(v154, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v166 = { let a = l64(v164); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v148); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v167 = v152;
											sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v167, mul64(splat64(4u64 as u64), add64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v112)), v148, v166);
											break 'b30;
										} else {
											break 'b30;
										}
									}
									if v137 {
										v182 = v131.wrapping_add(1u32);
										(v130, v131) = (v136, v182);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v127 = and_r(v18, v126);
					v128 = any(&v127);
					if v128 {
						v186 = lda_u32(add64(a0, splat64(344u64 as u64)), v127);
						(v222, v223) = (v127, 0u32);
						'l22: loop {
							v224 = any(&v222);
							if v224 {
								v227 = clt_r(splat(v223 as u32), v186);
								v228 = and_r(v222, v227);
								v229 = any(&v228);
								if v229 {
									'b38: {
										v232 = i76a67fe81132699f(cx, fp.wrapping_add(4608), v228, a0, a1, splat(v223 as u32));
										v233 = v232;
										v237 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v223) as u64)) as u64)), v228);
										v239 = ceq_r(v237, splat(1u32 as u32));
										v240 = v233;
										v242 = eor_r(v240, splat64(9223372036854775808u64 as u64));
										v243 = v239;
										v244 = bic_r(v228, v243);
										v245 = lo::<2, 4>(v242);
										v249 = bsl_r(v244, eor_r(((lo::<2, 4>(v240))), splat(2147483648u32 as u32)), v245);
										v252 = bsl_r(v244, splat(0u32 as u32), (lo::<2, 4>(shr64(v242, (32u64 as u32) % 64))));
										v253 = add64(a0, splat64(776u64 as u64));
										v256 = add64(v253, splat64(((16u32.wrapping_mul(v223) as u64)) as u64));
										v257 = { let a = l64(v256); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v259 = clt_r(v249, v257);
										v260 = and_r(v228, v259);
										v261 = any(&v260);
										if v261 {
											{ let a = l64(v256); let xs = words2(v249); let ys = [0; 8]; let b = bits(&v260); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v267 = add64(v256, splat64(4u64 as u64));
										v268 = { let a = l64(v267); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v270 = cgt_r(v249, v268);
										v271 = and_r(v228, v270);
										v272 = any(&v271);
										if v272 {
											{ let a = l64(v267); let xs = words2(v249); let ys = [0; 8]; let b = bits(&v271); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v277 = add64(v256, splat64(8u64 as u64));
										v278 = { let a = l64(v277); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = clt_r(v252, v278);
										v281 = and_r(v228, v280);
										v282 = any(&v281);
										if v282 {
											{ let a = l64(v277); let xs = words2(v252); let ys = [0; 8]; let b = bits(&v281); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v287 = add64(v256, splat64(12u64 as u64));
										v288 = { let a = l64(v287); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v290 = cgt_r(v252, v288);
										v291 = and_r(v228, v290);
										v292 = any(&v291);
										if v292 {
											{ let a = l64(v287); let xs = words2(v252); let ys = [0; 8]; let b = bits(&v291); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v229 {
										v298 = v223.wrapping_add(1u32);
										(v222, v223) = (v228, v298);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v190 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v192 = add64(a0, v190);
					v195 = add64(v192, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v197 = { let a = l64(v195); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v200 = v197;
					v201 = ceq_r(v200, splat((0i64 as i32) as u32));
					v204 = and_r(v201, cne_r(a2, splat((0i64 as i32) as u32)));
					v205 = bic_r(v18, v204);
					v206 = bsl_r(v205, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v207 = cne_r(v200, splat((0i64 as i32) as u32));
					v211 = and_r(v207, ceq_r(add_r(v200, a2), splat((0i64 as i32) as u32)));
					v212 = bic_r(v18, v211);
					v216 = sub_r(v206, bsl_r(v212, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v218 = cne_r(v216, splat((0i64 as i32) as u32));
					v219 = and_r(v18, v218);
					v220 = any(&v219);
					if v220 {
						v301 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v301); let xs = words2(v216); let ys = [0; 8]; let b = bits(&v219); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v307 = mul64(v44, sx64(a2));
				v308 = add64(a0, splat64(636u64 as u64));
				v309 = lo::<2, 4>(v307);
				v310 = { let a = l64(v308); let xs = words2(v309); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v313 = clt_r(add_r(v310, v309), v310);
				v314 = bic_r(v18, v313);
				v315 = bsl_r(v314, splat(0u32 as u32), splat(1u32 as u32));
				v316 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v316); let xs = words2(add_r((lo::<2, 4>(shr64(v307, (32u64 as u32) % 64))), v315)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			}
		}
	} else {
		i064b1c4adf191a93(cx, fp.wrapping_add(0), v18, v38, a1, a2);
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i233b71635136e1d8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v110: u32;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1) & 7] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1) & 7] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1) & 7] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1) & 7] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1) & 7] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32_o(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v65 = i15af50fa3127a620(cx, fp.wrapping_add(11776), v1, a1, v64, splat(a11 as u32));
				v66 = i895042e804c6aec8(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32_o(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v69);
					v83 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v69);
					v85 = bsl_r(v69, ceq_r(v79, v83), v67);
					(v88, v89, v90) = (v1, 0u32, v85);
					break 'b6;
				} else {
					(v88, v89, v90) = (v1, 0u32, v67);
					break 'b6;
				}
			}
			'l6: loop {
				v91 = any(&v88);
				if v91 {
					v96 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v88);
					v99 = and_r(clt_r(splat(v89 as u32), v96), v90);
					v100 = and_r(v88, v99);
					v101 = any(&v100);
					if v101 {
						v104 = icf5a06dad60b52c5(cx, fp.wrapping_add(11776), v100, a0, a1, a2, a3, a4, a5, a6, a7, a8, v89);
						v105 = icf5a06dad60b52c5(cx, fp.wrapping_add(11776), v100, a0, a1, a2, a3, a4, a5, a6, a10, v65, v89);
						v107 = bsl_r(v100, eq64(v104, v105), v90);
						if v101 {
							v110 = v89.wrapping_add(1u32);
							(v88, v89, v90) = (v100, v110, v107);
							continue 'l6;
						} else {
							v74 = v107;
							break 'b5;
						}
					} else {
						v74 = v90;
						break 'b5;
					}
				} else {
					v74 = v90;
					break 'b5;
				}
			}
		} else {
			v72 = i35322d778b48607a(cx, fp.wrapping_add(0), v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2383c37bc5de8537(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v14.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32 == 0u32)) {
			v43 = 4294967295u32;
			break 'b3;
		} else {
			v36 = i3ebc425619562a90(cx, fp.wrapping_add(2048), v2, a0, v21, a4);
			v40 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = if353219815566b76(cx, fp.wrapping_add(2048), v2, a1, v40);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i239c9cc316ca5761(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v9: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v186: u64;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: i64;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: R<4>;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: R<2>;
	let mut v178: u32;
	v9 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(36864), v9);
	v60 = (fp as u64).wrapping_add(53760);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ia215259217eebe44(cx, fp.wrapping_add(36864), v9, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(36864), v9, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v9, v104);
			v106 = bic_r(v9, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((fp as u64).wrapping_add(29696), 4);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32((((fp as u64).wrapping_add(29696)) as *mut u32).add(4 * r), v.0[r], v106.0[r]); } }
					v111 = fla((fp as u64).wrapping_add(19968), 296);
					v112 = fla((fp as u64).wrapping_add(29440), 4);
					v186 = (fp as u64).wrapping_add(29440);
					v113 = i4994a524a75f2895(cx, fp.wrapping_add(36864), v106, splat64(v57 as u64), v71, v74, v97, v111, v186);
					v115 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v116 = if4d177b29973b08b(cx, fp.wrapping_add(36864), v106, v57, v115);
					v117 = (fp as u64).wrapping_add(36864);
					core::ptr::copy((v57 as u64) as *const u8, (v117 as u64) as *mut u8, 176);
					v119 = (((v74 as u64)) as *const u64).read_unaligned();
					v121 = if4d177b29973b08b(cx, fp.wrapping_add(43520), v106, v117, ((v119 as u32)));
					v123 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v124 = if4d177b29973b08b(cx, fp.wrapping_add(36864), v106, v57, v123);
					v126 = (((v121.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v127 = (v126 as u32);
					v128 = fla((fp as u64).wrapping_add(31232), 152);
					zrob((fp as u64).wrapping_add(31232), &v106, 152);
					zro(at((fp as u64).wrapping_add(31232), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(j as u64 * 152)) as *mut u8);
					v132 = fla((fp as u64).wrapping_add(31268), 152);
					zro(at((fp as u64).wrapping_add(31268), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31268)).wrapping_add(j as u64 * 152)) as *mut u8);
					v135 = fla((fp as u64).wrapping_add(31304), 152);
					zro(at((fp as u64).wrapping_add(31304), iota(0), 152), &v106, 72);
					stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(31304)).wrapping_add(j as u64 * 152)) as *mut u8);
					v138 = fla((fp as u64).wrapping_add(31376), 152);
					stj_u8(v106, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(31376)).wrapping_add(j as u64 * 152)) as *mut u8);
					v140 = fla((fp as u64).wrapping_add(31380), 152);
					v142 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
					stj_u32(v106, splat(((v142 as i32)) as u32), |j| (((fp as u64).wrapping_add(31380)).wrapping_add(j as u64 * 152)) as *mut u8);
					if v107 {
						v147 = 0u32;
						'l12: loop {
							v148 = add64(v128, splat64(36u64 as u64));
							v149 = (v147 as u64);
							v150 = v149.wrapping_mul(4u64);
							v151 = add64(v148, splat64(v150 as u64));
							v154 = 436u32.wrapping_add(4u32.wrapping_mul(v127.wrapping_add(1u32)));
							v158 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(v147 as u32))));
							v161 = ld_u32((0u64.wrapping_add((v116 as u64))) as *const u8, ix_on(v106, v158), 1);
							stj_u32(v106, v161, |j| (((fp as u64).wrapping_add(31232).wrapping_add(36u64).wrapping_add((v150 as u64))).wrapping_add(j as u64 * 152)) as *mut u8);
							v163 = add64(v128, splat64(72u64 as u64));
							v164 = v149.wrapping_mul(8u64);
							v165 = add64(v163, splat64(v164 as u64));
							v170 = (((v71.wrapping_add((((4u32.wrapping_add(v147) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v171 = if4d177b29973b08b(cx, fp.wrapping_add(36864), v106, v57, v170);
							stj_u64(v106, splat64(v171 as u64), |j| (((fp as u64).wrapping_add(31232).wrapping_add(72u64).wrapping_add((v164 as u64))).wrapping_add(j as u64 * 152)) as *mut u8);
							if v107 {
								v178 = v147.wrapping_add(1u32);
								if v107 {
									if ((v178 < 9u32)) {
										v147 = v178;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v174 = i2291d1e8153673df(cx, fp.wrapping_add(36864), v106, v111, v128, v113, v109);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i23f8ddfc63ffa10d(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v94, v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = ie9950bacd58e7c5e(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = ic4146ec7bfd5e267(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v111, v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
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
		if v60 {
			ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v59);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i23fa5a90d8b04d8d(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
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
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(38912), v5);
	v54 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = fla((fp as u64).wrapping_add(26880), 216);
				ifdc679a1fedadb90(cx, fp.wrapping_add(38912), v100, v51, v65, v68, true);
				v106 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(58880), &v100, 216);
				v110 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v100, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				i22d96c7c8f2830dc(cx, fp.wrapping_add(38912), v100, v113, v110);
				v116 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v100, 64);
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v123 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v100, v51, v124);
				v126 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v100) as u64 * 64)) as *const u32).read_unaligned();
				id384c78cb96bb290(cx, fp.wrapping_add(38912), v100, v103, v119, 12u32, v119, v126, v123, v110, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `delta_guard_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i245cd32ac44fed8b(cx: &Cx, fp: *mut u8, k: R<2>, a24: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as u64);
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
	let mut v5: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: bool;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v131: u32;
	let mut v135: u32;
	let mut v137: i32;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v157: u32;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: u32;
	let mut v165: u32;
	let mut v179: u32;
	let mut v187: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (fp as u64).wrapping_add(7680);
		v78 = (fp as u64).wrapping_add(13312);
		i19e9b753e45abae6(cx, fp.wrapping_add(21504), v74);
		v80 = (fp as u64).wrapping_add(38400);
		core::ptr::copy((v80 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
		v83 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v74, v77, v48);
		v84 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v84 as u64) as *mut u8, 0, 32);
		(((v84 as u64)) as *mut u32).write_unaligned(v50);
		v87 = (fp as u64).wrapping_add(19204);
		(((v87 as u64)) as *mut u32).write_unaligned(v52);
		v89 = (fp as u64).wrapping_add(19208);
		(((v89 as u64)) as *mut u32).write_unaligned(v54);
		v91 = (fp as u64).wrapping_add(19212);
		(((v91 as u64)) as *mut u32).write_unaligned(v56);
		v93 = (fp as u64).wrapping_add(19216);
		(((v93 as u64)) as *mut u32).write_unaligned(v58);
		v95 = (fp as u64).wrapping_add(19220);
		(((v95 as u64)) as *mut u32).write_unaligned(v60);
		v97 = (fp as u64).wrapping_add(19224);
		(((v97 as u64)) as *mut u32).write_unaligned(v62);
		v99 = (fp as u64).wrapping_add(19228);
		(((v99 as u64)) as *mut u32).write_unaligned(v64);
		(v103, v104, v105) = (v74, 0u32, splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					'b9: {
						v115 = (v104 < v66);
						if v115 {
							v119 = bsl_r(v103, splat(if ((v104 < 8u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
							v122 = v119;
							break 'b9;
						} else {
							v122 = splat(if v115 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v123 = v122;
					v124 = and_r(v103, v123);
					v125 = any(&v124);
					if v125 {
						'b20: {
							v127 = v83.wrapping_add(320u64);
							v131 = (((v84.wrapping_add((((v104 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v135 = (((v127.wrapping_add(((4u32.wrapping_mul(v131) as u64))) as u64)) as *const u32).read_unaligned();
							v137 = (((v135 != 0u32)) as i32);
							if ((v137 == ((((((v68.wrapping_shr(v104 as u32) & 1u32)) != 0u32)) as i32)))) {
								v145 = bsl_r(v124, splat(if false { u32::MAX } else { 0 }), v105);
								v148 = v145;
								break 'b20;
							} else {
								v148 = v105;
								break 'b20;
							}
						}
						v149 = bic_r(v124, v73);
						v150 = any(&v149);
						if v150 {
							v152 = v104.wrapping_add(1u32);
							(v103, v104, v105) = (v149, v152, v148);
							continue 'l3;
						} else {
							v108 = v148;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v157 = 0u32;
						'l21: loop {
							'b27: {
								if v113 {
									v165 = 0u32;
									'l26: loop {
										(((a2.wrapping_add((((v157.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v165) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v179 = v165.wrapping_add(1u32);
											if v113 {
												if ((v179 < 32u32)) {
													v165 = v179;
													continue 'l26;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							}
							if v113 {
								v187 = v157.wrapping_add(1u32);
								if v113 {
									if ((v187 < v70)) {
										v157 = v187;
										continue 'l21;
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

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i248e710a5c6fab23(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v23: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = iba061f402a639593(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(splat(v19 as u32), a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = ifbc6126f5f295dec(cx, fp.wrapping_add(16384), v29, a0, splat(v15 as u32), v20, splat(2u32 as u32));
					v34 = ifbc6126f5f295dec(cx, fp.wrapping_add(16384), v29, a0, splat(v15 as u32), v20, splat(3u32 as u32));
					v35 = i6746ed621699291b(cx, fp.wrapping_add(8704), v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v39 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v29, v39, v36);
						continue 'l1;
					} else {
						v23 = v36;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i24d861d9b16c3f1d(cx: Cx) {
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
	ie3bd1890573914e3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

