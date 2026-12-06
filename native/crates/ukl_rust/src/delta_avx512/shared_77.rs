//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdbd6d5fead0a1b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v39: u64;
	let mut v40: bool;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: u64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v123: u64;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: bool;
	let mut v145: R<1>;
	let mut v152: R<2>;
	let mut v153: i64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v170: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v172: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v182: R<1>;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v173: R<1>;
	let mut v243: u32;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v248: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v208: R<1>;
	let mut v255: bool;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: u64;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v257: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v293: R<1>;
	let mut v306: bool;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v329: bool;
	let mut v369: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v371: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v381: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: u32;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v406: u32;
	let mut v407: bool;
	let mut v399: R<1>;
	let mut v466: u64;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v479: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v489: R<2>;
	let mut v490: i64;
	let mut v491: R<2>;
	let mut v492: u64;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v514: R<1>;
	let mut v515: u32;
	let mut v516: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v439: u32;
	let mut v440: u32;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v500: R<2>;
	let mut v504: R<2>;
	let mut v517: bool;
	let mut v418: R<2>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: u64;
	let mut v432: R<1>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v519: R<1>;
	let mut v435: u32;
	let mut v447: u32;
	let mut v535: R<2>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: u32;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v549: u32;
	let mut v550: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v525: R<1>;
	let mut v551: bool;
	let mut v560: u32;
	let mut v561: bool;
	let mut v553: R<1>;
	let mut v564: R<1>;
	let mut v567: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v594: R<1>;
	let mut v572: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: u64;
	let mut v586: R<1>;
	let mut v607: u32;
	let mut v602: R<2>;
	let mut v589: u32;
	let mut v596: R<2>;
	let mut v597: u32;
	let mut v603: R<2>;
	let mut v605: R<1>;
	let mut v622: u32;
	let mut v598: i64;
	let mut v600: R<2>;
	let mut v613: u32;
	let mut v616: u32;
	v11 = k;
	v32 = 0u32;
	v39 = 0u64;
	v40 = false;
	v42 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v11, splat(v42 as u32), splat64(v39 as u64), splat64(v39 as u64), splat64(v39 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v40 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v56 = any(&v44);
		if v56 {
			v59 = cne_r(v45, splat(4294967295u32 as u32));
			v60 = and_r(v44, v59);
			v61 = any(&v60);
			if v61 {
				v64 = fla((fp as u64).wrapping_add(768), 80);
				v65 = fla((fp as u64).wrapping_add(3328), 80);
				i026a0bc39dc77f50(cx, fp.wrapping_add(9728), v60, a0, v45);
				v67 = fla((fp as u64).wrapping_add(18432), 80);
				cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v60, 80);
				cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3328), &v60, 80);
				v71 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v73 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v75 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v77 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v79 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v81 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v83 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v85 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v87 = cne_r(ld_u8(((fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v88 = bsl_w(v60, v71, v46);
				v89 = bsl_w(v60, v73, v47);
				v90 = bsl_w(v60, v75, v48);
				v91 = bsl_r(v60, v77, v49);
				v92 = bsl_r(v60, v79, v50);
				v93 = bsl_r(v60, v81, v51);
				v94 = bsl_r(v60, v83, v52);
				v95 = bsl_r(v60, v85, v53);
				v96 = bsl_r(v60, v87, v54);
				v97 = sub_r(v93, v92);
				v98 = a0.wrapping_add(184u64);
				{ let f = at((fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v60) & 15] as *const u8, (v98 as u64) as *mut u8, 80); }
				v101 = ceq_r(v97, splat(0u32 as u32));
				v102 = and_r(v60, v101);
				v103 = bic_r(v60, v102);
				v104 = any(&v103);
				if v104 {
					'b12: {
						v107 = v96;
						v108 = and_r(v103, v107);
						v109 = any(&v108);
						if v109 {
							'b13: {
								v112 = a0.wrapping_add(304u64);
								v113 = (((v112 as u64)) as *const u32).read_unaligned();
								if ((v113 != 0u32)) {
									v123 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v131 = lda_u64(add64(v88, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v123.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v108);
									v134 = v131;
									break 'b13;
								} else {
									v134 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v136 = eq64(v134, splat64(0u64 as u64));
							v137 = and_r(v108, v136);
							v139 = bsl_r(v137, add_r(v55, v97), v55);
							v140 = orr_r(v102, v137);
							v141 = bic_r(v108, v140);
							v142 = any(&v141);
							if v142 {
								v145 = lda_u32(add64(v88, splat64(632u64 as u64)), v141);
								v152 = mul64(shr64(add64(add64(v134, mul64(splat64(4u64 as u64), add64(cat_w(v145, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v153 = ifb0ebf1c9554a379(cx, fp.wrapping_add(9728), v141, a0, 0u32);
								v164 = lda_u32(add64(v88, add64(v134, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((v153 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v145)), R([vdupq_n_u32(0); 1])))), v141);
								(v167, v168, v169) = (v141, v164, v139);
								'l20: loop {
									'b28: {
										v170 = any(&v167);
										if v170 {
											v176 = cne_r(v168, splat(0u32 as u32));
											v177 = and_r(v167, v176);
											v178 = any(&v177);
											if v178 {
												'b35: {
													v182 = sub_r(add_r(v92, v168), splat(1u32 as u32));
													v183 = (((v112 as u64)) as *const u32).read_unaligned();
													v184 = i159147456afd710f(cx, fp.wrapping_add(9728), v177, splat64(a0 as u64), v64, v182, splat(v183 as u32));
													v185 = ceq_r(v184, splat((0i64 as i32) as u32));
													v186 = v185;
													v187 = and_r(v177, v186);
													v188 = any(&v187);
													if v188 {
														v191 = i07adbe11e6a3852a(cx, fp.wrapping_add(9728), v187, splat64(a0 as u64), v64, v182);
														v193 = bsl_r(v187, ceq_r(v191, R([vdupq_n_u32(0); 1])), v185);
														v196 = v193;
														break 'b35;
													} else {
														v196 = v185;
														break 'b35;
													}
												}
												v197 = v196;
												v198 = and_r(v177, v197);
												v200 = bsl_r(v198, add_r(v169, splat(1u32 as u32)), v169);
												if v178 {
													v208 = lda_u32(add64(v88, add64(v152, cat_w(mul_r(splat(4u32 as u32), sub_r(v168, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v177);
													(v167, v168, v169) = (v177, v208, v200);
													continue 'l20;
												} else {
													v172 = v200;
													break 'b28;
												}
											} else {
												v172 = v169;
												break 'b28;
											}
										} else {
											v172 = v169;
											break 'b28;
										}
									}
									v173 = orr_r(v140, v141);
									(v117, v118) = (v173, v172);
									break 'b12;
								}
							} else {
								(v117, v118) = (v140, v139);
								break 'b12;
							}
						} else {
							(v117, v118) = (v102, v55);
							break 'b12;
						}
					}
					v119 = bic_r(v103, v117);
					v120 = any(&v119);
					if v120 {
						'b21: {
							v211 = a0.wrapping_add(304u64);
							v212 = (((v211 as u64)) as *const u32).read_unaligned();
							v213 = (v212 != 0u32);
							if v213 {
								v216 = ib6a91eb4a42f6d25(cx, fp.wrapping_add(9728), v119, a0, v45);
								v218 = bsl_r(v119, ceq_r(v216, R([vdupq_n_u32(0); 1])), splat(if v213 { u32::MAX } else { 0 }));
								v221 = v218;
								break 'b21;
							} else {
								v221 = splat(if v213 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v222 = v221;
						v223 = and_r(v119, v222);
						v224 = orr_r(v117, v223);
						v225 = bic_r(v119, v224);
						v226 = any(&v225);
						if v226 {
							v228 = ie06db13f6885db70(cx, fp.wrapping_add(9728), v225, splat64(a0 as u64), v64);
							v229 = v228;
							v230 = and_r(v225, v229);
							v231 = a0.wrapping_add(332u64);
							v232 = (((base_on(&v230, (v231 as u64)) as u64)) as *const u32).read_unaligned();
							v233 = a0.wrapping_add(328u64);
							v234 = (((base_on(&v230, (v233 as u64)) as u64)) as *const u32).read_unaligned();
							v237 = bsl_r(v230, add_r(v118, splat(v232.wrapping_sub(v234) as u32)), v118);
							v238 = orr_r(v224, v230);
							v239 = bic_r(v225, v238);
							v240 = any(&v239);
							if v240 {
								v243 = (((v211 as u64)) as *const u32).read_unaligned();
								if ((v243 == 0u32)) {
									v248 = bsl_r(v239, add_r(v237, v97), v237);
									(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v248);
									continue 'l1;
								} else {
									if v240 {
										(v253, v254) = (v239, splat(0u32 as u32));
										'l40: loop {
											'b45: {
												v255 = any(&v253);
												if v255 {
													'b46: {
														v263 = (((v211 as u64)) as *const u32).read_unaligned();
														v264 = clt_r(v254, splat(v263 as u32));
														v266 = and_r(v264, clt_r(v254, v95));
														v267 = v266;
														v268 = and_r(v253, v267);
														v269 = any(&v268);
														if v269 {
															v274 = lda_u8(add64(v89, cat_w(v254, R([vdupq_n_u32(0); 1]))), v268);
															v275 = v274;
															v277 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v284 = bsl_r(v268, ceq_r(v275, and_r((lo::<1, 2>(shrv64(splat64(v277 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v254), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v266);
															v287 = v284;
															break 'b46;
														} else {
															v287 = v266;
															break 'b46;
														}
													}
													v288 = v287;
													v289 = and_r(v253, v288);
													v290 = any(&v289);
													if v290 {
														v293 = bsl_r(v289, add_r(v254, splat(1u32 as u32)), v254);
														(v253, v254) = (v289, v293);
														continue 'l40;
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											'b52: {
												v257 = (((v211 as u64)) as *const u32).read_unaligned();
												v259 = ceq_r(v254, splat(v257 as u32));
												v260 = and_r(v239, v259);
												v261 = any(&v260);
												if v261 {
													(v303, v304, v305) = (v260, v92, v93);
													'l51: loop {
														'b59: {
															v306 = any(&v303);
															if v306 {
																v309 = clt_r(v304, v305);
																v310 = and_r(v303, v309);
																v311 = any(&v310);
																if v311 {
																	v315 = R([{ let r = 0usize; vshlq_u32(add_r(v304, v305).0[r], vdupq_n_s32(-1)) }]);
																	v316 = i159147456afd710f(cx, fp.wrapping_add(9728), v310, splat64(a0 as u64), v64, v315, v254);
																	v318 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																	v319 = and_r(v310, v318);
																	v320 = bic_r(v310, v318);
																	v322 = bsl_r(v319, add_r(v315, splat(1u32 as u32)), v304);
																	v323 = bsl_r(v320, v315, v305);
																	(v303, v304, v305) = (v310, v322, v323);
																	continue 'l51;
																} else {
																	(v326, v327, v328) = (v260, v304, v93);
																	break 'b59;
																}
															} else {
																(v326, v327, v328) = (v260, v304, v93);
																break 'b59;
															}
														}
														'l59: loop {
															'b67: {
																v329 = any(&v326);
																if v329 {
																	v337 = clt_r(v327, v328);
																	v338 = and_r(v326, v337);
																	v339 = any(&v338);
																	if v339 {
																		v343 = R([{ let r = 0usize; vshlq_u32(add_r(v327, v328).0[r], vdupq_n_s32(-1)) }]);
																		v344 = i159147456afd710f(cx, fp.wrapping_add(9728), v338, splat64(a0 as u64), v64, v343, v254);
																		v346 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v344.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																		v347 = and_r(v338, v346);
																		v348 = bic_r(v338, v346);
																		v350 = bsl_r(v347, add_r(v343, splat(1u32 as u32)), v327);
																		v351 = bsl_r(v348, v343, v328);
																		(v326, v327, v328) = (v338, v350, v351);
																		continue 'l59;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															}
															v333 = bsl_r(v260, add_r(v237, sub_r(v327, v304)), v237);
															v334 = orr_r(v238, v260);
															(v298, v299) = (v334, v333);
															break 'b52;
														}
													}
												} else {
													(v298, v299) = (v238, v237);
													break 'b52;
												}
											}
											v300 = bic_r(v239, v298);
											v301 = any(&v300);
											if v301 {
												v354 = fla((fp as u64).wrapping_add(9728), 80);
												cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v300, 80);
												v356 = fla((fp as u64).wrapping_add(9792), 80);
												v357 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v358 = v357;
												v359 = bic_r(v300, v358);
												v360 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
												v362 = lda_u32(add64(v360, splat64(36u64 as u64)), v359);
												v363 = bsl_r(v359, v362, splat(0u32 as u32));
												(v366, v367, v368) = (v300, 0u32, splat(4294967295u32 as u32));
												'l60: loop {
													'b70: {
														v369 = any(&v366);
														if v369 {
															v373 = clt_r(splat(v367 as u32), v363);
															v376 = and_r(v373, ceq_r(v368, splat(4294967295u32 as u32)));
															v377 = and_r(v366, v376);
															v378 = any(&v377);
															if v378 {
																v381 = ia753f02077f7267c(cx, fp.wrapping_add(9728), v377, v64, v367);
																v383 = lda_u32(add64(v381, splat64(4u64 as u64)), v377);
																v384 = ceq_r(v383, splat(2u32 as u32));
																v385 = v384;
																v386 = and_r(v377, v385);
																v388 = lda_u32(add64(v381, splat64(0u64 as u64)), v386);
																v389 = (((base_on(&v386, (v211 as u64)) as u64)) as *const u32).read_unaligned();
																v391 = and_r(v384, cge_r(v388, splat(v389 as u32)));
																(v394, v395, v396) = (v377, 0u32, v391);
																'l71: loop {
																	'b80: {
																		v397 = any(&v394);
																		if v397 {
																			'b84: {
																				v406 = (((v211 as u64)) as *const u32).read_unaligned();
																				v407 = (v395 < v406);
																				if v407 {
																					v410 = bsl_r(v394, v396, splat(if v407 { u32::MAX } else { 0 }));
																					v413 = v410;
																					break 'b84;
																				} else {
																					v413 = splat(if v407 { u32::MAX } else { 0 });
																					break 'b84;
																				}
																			}
																			v414 = v413;
																			v415 = and_r(v394, v414);
																			v416 = any(&v415);
																			if v416 {
																				v418 = add64(v381, splat64(8u64 as u64));
																				v422 = lda_u16(add64(v418, splat64(((2u32.wrapping_mul(v395) as u64)) as u64)), v415);
																				v423 = v422;
																				v425 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v432 = bsl_r(v415, ceq_r(v423, splat(((((v425.wrapping_shr(((4u32.wrapping_mul(v395) as u64)) as u32) as u32)) & 15u32)) as u32)), v396);
																				if v416 {
																					v435 = v395.wrapping_add(1u32);
																					(v394, v395, v396) = (v415, v435, v432);
																					continue 'l71;
																				} else {
																					v399 = v432;
																					break 'b80;
																				}
																			} else {
																				v399 = v396;
																				break 'b80;
																			}
																		} else {
																			v399 = v396;
																			break 'b80;
																		}
																	}
																	'b92: {
																		v401 = ceq_r(v399, R([vdupq_n_u32(0); 1]));
																		v402 = and_r(v377, v401);
																		v403 = bic_r(v377, v402);
																		v404 = any(&v403);
																		if v404 {
																			ia6790d07528d5b05(cx, fp.wrapping_add(9728), v403, splat64(a0 as u64), v381);
																			v439 = (((v231 as u64)) as *const u32).read_unaligned();
																			v440 = (((v233 as u64)) as *const u32).read_unaligned();
																			v442 = bsl_r(v403, splat(v439.wrapping_sub(v440) as u32), v368);
																			v445 = v442;
																			break 'b92;
																		} else {
																			v445 = v368;
																			break 'b92;
																		}
																	}
																	if v378 {
																		v447 = v367.wrapping_add(1u32);
																		(v366, v367, v368) = (v377, v447, v445);
																		continue 'l60;
																	} else {
																		v371 = v445;
																		break 'b70;
																	}
																}
															} else {
																v371 = v368;
																break 'b70;
															}
														} else {
															v371 = v368;
															break 'b70;
														}
													}
													if v301 {
														'b83: {
															v450 = ceq_r(v371, splat(4294967295u32 as u32));
															v451 = v450;
															v452 = and_r(v300, v451);
															v453 = (((base_on(&v452, (v211 as u64)) as u64)) as *const u32).read_unaligned();
															v455 = and_r(v450, splat(if ((v453 == 1u32)) { u32::MAX } else { 0 }));
															v457 = and_r(v455, ne64(v90, splat64(0u64 as u64)));
															v460 = and_r(v457, cne_r(v91, splat(2u32 as u32)));
															v461 = and_r(v300, v460);
															v462 = any(&v461);
															if v462 {
																v466 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v470 = i6706a8d0c988bf7b(cx, fp.wrapping_add(9728), v461, v90, splat(((((v466.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v472 = v470;
																v474 = ne64(v472, splat64(0u64 as u64));
																v475 = and_r(v461, v474);
																v476 = any(&v475);
																if v476 {
																	'b93: {
																		v489 = fla((fp as u64).wrapping_add(8192), 4);
																		v490 = ifb0ebf1c9554a379(cx, fp.wrapping_add(9728), v475, a0, 0u32);
																		v491 = fla((fp as u64).wrapping_add(8448), 4);
																		v492 = (l64(v472)[first(&v475) & 15] as u64);
																		v494 = eq64(v472, splat64(v492 as u64));
																		v495 = bic_r(v475, v494);
																		v496 = any(&v495);
																		if v496 {
																			id54f0c46df02fac8(cx, fp.wrapping_add(9728), v475, v472, splat64(v490 as u64));
																			v500 = fla((fp as u64).wrapping_add(11264), 4);
																			cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v475, 8);
																			break 'b93;
																		} else {
																			ib19015367d6065d6(cx, fp.wrapping_add(9728), v475, v492, splat64(v490 as u64));
																			v504 = fla((fp as u64).wrapping_add(11264), 4);
																			cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v475, 8);
																			break 'b93;
																		}
																	}
																	cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(8448), &v475, 8);
																	v508 = fla((fp as u64).wrapping_add(8320), 4);
																	v509 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																	v510 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																	v512 = bsl_r(v475, sub_r(v509, v510), v371);
																	v479 = v512;
																	break 'b83;
																} else {
																	v479 = v371;
																	break 'b83;
																}
															} else {
																v479 = v371;
																break 'b83;
															}
														}
														cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v300, 80);
														v481 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v482 = v481;
														v483 = bic_r(v300, v482);
														v484 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
														v486 = lda_u32(add64(v484, splat64(36u64 as u64)), v483);
														v487 = bsl_r(v483, v486, splat(0u32 as u32));
														(v514, v515, v516) = (v300, 0u32, v479);
														'l89: loop {
															'b102: {
																v517 = any(&v514);
																if v517 {
																	v527 = clt_r(splat(v515 as u32), v487);
																	v530 = and_r(v527, ceq_r(v516, splat(4294967295u32 as u32)));
																	v531 = and_r(v514, v530);
																	v532 = any(&v531);
																	if v532 {
																		v535 = ia753f02077f7267c(cx, fp.wrapping_add(9728), v531, v64, v515);
																		v537 = lda_u32(add64(v535, splat64(4u64 as u64)), v531);
																		v538 = ceq_r(v537, splat(0u32 as u32));
																		v539 = v538;
																		v540 = and_r(v531, v539);
																		v542 = lda_u32(add64(v535, splat64(0u64 as u64)), v540);
																		v543 = (((base_on(&v540, (v211 as u64)) as u64)) as *const u32).read_unaligned();
																		v545 = and_r(v538, ceq_r(v542, splat(v543 as u32)));
																		(v548, v549, v550) = (v531, 0u32, v545);
																		'l103: loop {
																			'b108: {
																				v551 = any(&v548);
																				if v551 {
																					'b109: {
																						v560 = (((v211 as u64)) as *const u32).read_unaligned();
																						v561 = (v549 < v560);
																						if v561 {
																							v564 = bsl_r(v548, v550, splat(if v561 { u32::MAX } else { 0 }));
																							v567 = v564;
																							break 'b109;
																						} else {
																							v567 = splat(if v561 { u32::MAX } else { 0 });
																							break 'b109;
																						}
																					}
																					v568 = v567;
																					v569 = and_r(v548, v568);
																					v570 = any(&v569);
																					if v570 {
																						v572 = add64(v535, splat64(8u64 as u64));
																						v576 = lda_u16(add64(v572, splat64(((2u32.wrapping_mul(v549) as u64)) as u64)), v569);
																						v577 = v576;
																						v579 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v586 = bsl_r(v569, ceq_r(v577, splat(((((v579.wrapping_shr(((4u32.wrapping_mul(v549) as u64)) as u32) as u32)) & 15u32)) as u32)), v550);
																						if v570 {
																							v589 = v549.wrapping_add(1u32);
																							(v548, v549, v550) = (v569, v589, v586);
																							continue 'l103;
																						} else {
																							v553 = v586;
																							break 'b108;
																						}
																					} else {
																						v553 = v550;
																						break 'b108;
																					}
																				} else {
																					v553 = v550;
																					break 'b108;
																				}
																			}
																			'b116: {
																				v555 = ceq_r(v553, R([vdupq_n_u32(0); 1]));
																				v556 = and_r(v531, v555);
																				v557 = bic_r(v531, v556);
																				v558 = any(&v557);
																				if v558 {
																					'b121: {
																						if v558 {
																							v607 = (((v211 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v607)) {
																								(v596, v597) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l124: loop {
																									v598 = ifb0ebf1c9554a379(cx, fp.wrapping_add(9728), v557, a0, v597);
																									v600 = ia36bd51a904162b8(cx, fp.wrapping_add(9728), v557, v88, 0u32, v596, splat64(((v598 as u64)) as u64));
																									if v558 {
																										v613 = v597.wrapping_add(1u32);
																										if v558 {
																											v616 = (((v211 as u64)) as *const u32).read_unaligned();
																											if ((v613 < v616)) {
																												(v596, v597) = (v600, v613);
																												continue 'l124;
																											} else {
																												v602 = v600;
																												break 'b121;
																											}
																										} else {
																											v602 = v600;
																											break 'b121;
																										}
																									} else {
																										v602 = v600;
																										break 'b121;
																									}
																								}
																							} else {
																								v602 = splat64(2611923443488327891u64 as u64);
																								break 'b121;
																							}
																						} else {
																							v602 = splat64(2611923443488327891u64 as u64);
																							break 'b121;
																						}
																					}
																					v603 = ibcbd3c16d4f7898b(cx, fp.wrapping_add(9728), v557, v88, 0u32, v515, v602);
																					v605 = bsl_r(v557, (lo::<1, 2>(v603)), v516);
																					v594 = v605;
																					break 'b116;
																				} else {
																					v594 = v516;
																					break 'b116;
																				}
																			}
																			if v532 {
																				v622 = v515.wrapping_add(1u32);
																				(v514, v515, v516) = (v531, v622, v594);
																				continue 'l89;
																			} else {
																				v519 = v594;
																				break 'b102;
																			}
																		}
																	} else {
																		v519 = v516;
																		break 'b102;
																	}
																} else {
																	v519 = v516;
																	break 'b102;
																}
															}
															v521 = ceq_r(v519, splat(4294967295u32 as u32));
															v522 = bic_r(v300, v521);
															v525 = bsl_r(v300, add_r(v299, bsl_r(v522, v519, v97)), v299);
															(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v525);
															continue 'l1;
														}
													} else {
														(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v299);
														continue 'l1;
													}
												}
											} else {
												(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v299);
												continue 'l1;
											}
										}
									} else {
										(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v237);
										continue 'l1;
									}
								}
							} else {
								(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v237);
								continue 'l1;
							}
						} else {
							(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v118);
							continue 'l1;
						}
					} else {
						(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v118);
						continue 'l1;
					}
				} else {
					(v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55) = (v60, v94, v88, v89, v90, v91, v92, v93, v94, v95, v96, v55);
					continue 'l1;
				}
			} else {
				return v55;
			}
		} else {
			return v55;
		}
	}
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdcdb6e86f114761(cx: Cx) {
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
	ie6a594ff4276e01d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `chains_measure_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdcfaa2912e64e8f(cx: Cx) {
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
	if3ecc309cc61499b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd5714ffb1ae67b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v31: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32_o(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i0284e7c6768c3604(cx, fp.wrapping_add(10240), v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 1]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = if957ad114783aa26(cx, fp.wrapping_add(10240), v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife1f1212e288778c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = if762121b01fc084b(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				i6bfcefcb98dbaecb(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				id097e43695e3481e(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				ie0dc3d64bfa40e19(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				i11895fd5d0715c39(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				i48b623a094806678(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rg_read`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife2ba835ab42b78a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	'b3: {
		v3 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v25 = ceq_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v30 = lda_u32_o(add64(a0, cat_w(a2, R([vdupq_n_u32(0); 1]))), v27);
		v32 = orr_r(v25, cne_r(v30, splat(5u32 as u32)));
		v33 = v32;
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
			v41 = and_r(v40, splat(255u32 as u32));
			v42 = cge_r(v41, splat(2u32 as u32));
			v46 = bsl_r(v34, ceq_r(and_r(v42, cle_r(v41, splat(5u32 as u32))), R([vdupq_n_u32(0); 1])), v32);
			v49 = v46;
			break 'b3;
		} else {
			v49 = v32;
			break 'b3;
		}
	}
	'b8: {
		v50 = v49;
		v51 = and_r(v3, v50);
		v52 = bic_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = add_r(a2, splat(32u32 as u32));
			v56 = add_r(v55, splat(16u32 as u32));
			v59 = lda_u32_o(add64(a0, cat_w(v55, R([vdupq_n_u32(0); 1]))), v52);
			v60 = ceq_r(v59, splat(2u32 as u32));
			v61 = v60;
			v62 = and_r(v52, v61);
			v66 = lda_u32_o(add64(a0, cat_w(add_r(v55, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
			v69 = and_r(v60, ceq_r(and_r(v66, splat(255u32 as u32)), v24));
			v70 = and_r(v69, splat(1));
			v73 = lda_u32_o(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 1]))), v52);
			v74 = ceq_r(v73, splat(2u32 as u32));
			v75 = v74;
			v76 = and_r(v52, v75);
			v80 = lda_u32_o(add64(a0, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v76);
			v86 = ceq_r(v70, and_r(and_r(v74, ceq_r(and_r(v80, splat(255u32 as u32)), v24)), splat(1)));
			v87 = and_r(v52, v86);
			v88 = orr_r(v51, v87);
			v89 = bic_r(v52, v88);
			v90 = any(&v89);
			if v90 {
				v95 = v69;
				v96 = bic_r(v89, v95);
				v97 = bsl_r(v96, v56, v55);
				v98 = bsl_r(v96, v55, v56);
				v101 = lda_u32_o(add64(a0, cat_w(v98, R([vdupq_n_u32(0); 1]))), v89);
				v102 = ceq_r(v101, splat(4u32 as u32));
				v104 = orr_r(v102, ceq_r(v101, splat(5u32 as u32)));
				v105 = v104;
				v106 = bic_r(v89, v105);
				v107 = ceq_r(v101, splat(2u32 as u32));
				v108 = v107;
				v109 = and_r(v106, v108);
				v113 = lda_u32_o(add64(a0, cat_w(add_r(v98, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v109);
				v117 = orr_r(v104, and_r(v107, cne_r(and_r(v113, splat(255u32 as u32)), v24)));
				v121 = lda_u32_o(add64(a0, cat_w(add_r(v97, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v89);
				v123 = and_r(R([{ let r = 0usize; vshlq_u32(v121.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
				v124 = ceq_r(v117, R([vdupq_n_u32(0); 1]));
				v125 = v124;
				v126 = bic_r(v89, v125);
				v130 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v126);
				v133 = orr_r(v124, cge_r(v123, v130));
				v134 = and_r(v89, v133);
				v135 = orr_r(v88, v134);
				v136 = bic_r(v89, v135);
				v137 = any(&v136);
				if v137 {
					v146 = lda_u32_o(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v123)))), R([vdupq_n_u32(0); 1]))), v136);
					v147 = cne_r(v146, splat(1u32 as u32));
					v148 = v147;
					v149 = bic_r(v136, v148);
					v153 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v149);
					v158 = orr_r(v147, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v153.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v123.0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32)));
					v159 = and_r(v136, v158);
					v160 = orr_r(v135, v159);
					v161 = bic_r(v136, v160);
					v162 = any(&v161);
					if v162 {
						v165 = bic_r(v161, v95);
						(((a3 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v165, splat(1u32 as u32), splat(0u32 as u32)))[last(&v161)] as u32));
						(((a4 as u64)) as *mut u32).write_unaligned((words1(v123)[last(&v161)] as u32));
						v169 = bsl_r(v161, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v93 = v169;
						break 'b8;
					} else {
						v93 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v93 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			} else {
				v93 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v93 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v93;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife3bb79d23dad25e(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i794307f466c737b1(cx, fp.wrapping_add(8192), v1, v61);
	return;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife4a683fc89d7e78(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = if762121b01fc084b(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				i6bfcefcb98dbaecb(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				id097e43695e3481e(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				ie0dc3d64bfa40e19(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				i11895fd5d0715c39(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				ia09c4585b2cc313f(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_sketch_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife563e54f0d97e59(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(39936), v6);
	v55 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = if762121b01fc084b(cx, fp.wrapping_add(39936), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = id2ad57e00e046617(cx, fp.wrapping_add(39936), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			i6bfcefcb98dbaecb(cx, fp.wrapping_add(39936), v6, v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v6, v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 64);
			id097e43695e3481e(cx, fp.wrapping_add(39936), v6, v132, v128);
			v135 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v6, v52, v138);
			v141 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v6, v52, v141);
			icf9cd5fbc6979b0b(cx, fp.wrapping_add(39936), v6, v121, v139, v142, v78, a30, a31, a27, a28, v77);
			return ;
		}
	}
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife59366a095a4ec5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v35: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v86: R<1>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v89: R<2>;
	let mut v107: u32;
	'b5: {
		v4 = k;
		v17 = i818ba08022da55d0(cx, fp.wrapping_add(8192), v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(((4u32.wrapping_mul(v38) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = i20be80bfa59271df(cx, fp.wrapping_add(8192), v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = i0eca05bfa1363549(cx, fp.wrapping_add(8192), v53, a0, a1, a2, v88);
										ie240f68871c3129d(cx, fp.wrapping_add(8192), v53, a5, a6, v88, v89);
										if v54 {
											v107 = v88.wrapping_add(1u32);
											if v54 {
												if ((v107 < a4)) {
													v88 = v107;
													continue 'l30;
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
							} else {
								break 'b27;
							}
						}
						v93 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v94 = mul_r(splat(4u32 as u32), a6);
						stg_u32_o((0u64.wrapping_add((v93 as u64)).wrapping_add((a5 as u64))) as *mut u8, v94, 1, v53, splat((-1i64 as i32) as u32));
						i0d70682d4eb91e0a(cx, fp.wrapping_add(9728), v53, a5, a6, (-1i64 as i32));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife90936591a8442e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v3: R<1>;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	'b5: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = (l64(a0)[first(&v0) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(8u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32_o(add64(v23, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v31 = add64(a0, splat64(52u64 as u64));
				v32 = lda_u32(v31, v0);
				v33 = ceq_r(v32, splat(4u32 as u32));
				v34 = v33;
				v35 = and_r(v0, v34);
				v37 = lda_u32(add64(a0, splat64(44u64 as u64)), v35);
				v40 = and_r(v33, ceq_r(v37, splat(1u32 as u32)));
				v41 = and_r(v0, v40);
				v42 = any(&v41);
				if v42 {
					v48 = ceq_r(v30, splat(1u32 as u32));
					v49 = v48;
					v50 = and_r(v41, v49);
					v51 = lda_u64(v22, v50);
					v57 = lda_u32_o(add64(v51, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v59 = lda_u32(add64(a0, splat64(48u64 as u64)), v50);
					v61 = and_r(v48, ceq_r(v57, v59));
					(v64, v65) = (v41, v61);
					break 'b6;
				} else {
					(v64, v65) = (v3, splat(if v13 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v66 = bic_r(v0, v64);
			v67 = lda_u32(v31, v66);
			v69 = ceq_r(v67, splat(4u32 as u32));
			v70 = and_r(v66, v69);
			v72 = bsl_r(v70, ceq_r(v30, splat(3u32 as u32)), v65);
			v73 = orr_r(v64, v70);
			v74 = bic_r(v66, v73);
			v76 = bsl_r(v74, ceq_r(v30, splat(0u32 as u32)), v72);
			v46 = v76;
			break 'b5;
		} else {
			v44 = ic8fe1f9b37e41453(cx, fp.wrapping_add(0), v0, v16, a1);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea973e6a8f1d329(cx: Cx) {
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
	ia5aff2072cf87d4b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_hole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeaa71760f43fa7f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v29: u32;
	let mut v31: bool;
	let mut v33: u32;
	v1 = k;
	v9 = a0.wrapping_add(324u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v11 as u32), a1), splat(0u32 as u32))));
	if ((0u32 < v10)) {
		v18 = 0u32;
		'l3: loop {
			'b6: {
				v19 = 4u32.wrapping_mul(v18);
				v20 = add_r(v15, splat(v19 as u32));
				v22 = add64(splat64(a0 as u64), cat_w(v20, R([vdupq_n_u32(0); 1])));
				if ((v18 == 0u32)) {
					v29 = 4294967295u32;
					break 'b6;
				} else {
					v29 = 0u32;
					break 'b6;
				}
			}
			{ let i = words1(v20); stj_u32(v1, splat(v29 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v31 = any(&v1);
			if v31 {
				v33 = v18.wrapping_add(1u32);
				if v31 {
					if ((v33 < v10)) {
						v18 = v33;
						continue 'l3;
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

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeb2060a6f9b1ea1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v70: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v76: R<1>;
	let mut v83: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, 0u32, splat(v11 as u32), v5);
			'l3: loop {
				'b7: {
					v34 = add64(a0, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v28)) as u64)) as u64));
					v35 = lda_u32(v34, v27);
					v37 = ne64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v38 = v37;
					v39 = and_r(v27, v38);
					v40 = any(&v39);
					if v40 {
						v45 = lda_u32(v34, v39);
						v48 = bsl_r(v39, eq64(cat_w(v45, R([vdupq_n_u32(0); 1])), a1), v37);
						v51 = v48;
						break 'b7;
					} else {
						v51 = v37;
						break 'b7;
					}
				}
				'b12: {
					v52 = v51;
					v53 = and_r(v27, v52);
					v54 = any(&v53);
					if v54 {
						'b13: {
							if ((v28 == 0u32)) {
								v70 = splat(5u32 as u32);
								break 'b13;
							} else {
								'b18: {
									v68 = (v28 == 2u32);
									if v68 {
										v78 = splat(if v68 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v76 = bsl_r(v53, splat(if ((v28 == 3u32)) { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }));
										v78 = v76;
										break 'b18;
									}
								}
								v79 = v78;
								v80 = bic_r(v53, v79);
								v81 = bsl_r(v80, splat(3u32 as u32), splat(4u32 as u32));
								v70 = v81;
								break 'b13;
							}
						}
						v72 = bsl_r(v53, ceq_r(v70, a2), v51);
						v59 = v72;
						break 'b12;
					} else {
						v59 = v51;
						break 'b12;
					}
				}
				'b21: {
					v60 = v59;
					v61 = and_r(v27, v60);
					v62 = bsl_r(v61, splat(v28 as u32), v29);
					v63 = orr_r(v30, v61);
					v64 = bic_r(v27, v63);
					v65 = any(&v64);
					if v65 {
						v83 = v28.wrapping_add(1u32);
						if v65 {
							if ((v83 < 7u32)) {
								(v27, v28, v29, v30) = (v64, v83, v62, v63);
								continue 'l3;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v42 = bic_r(v1, v63);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v62);
				v25 = v43;
				break 'b4;
			}
		} else {
			v23 = i739bcc51bf7f2e50(cx, fp.wrapping_add(0), v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `k0_args`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifefb6a9671fe136d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	v0 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(40u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = if58729d1bbe42ed3(cx, fp.wrapping_add(4096), v0, v18, v19, v20, a5);
	(v23, v24, v25, v26, v27) = (v0, v21, v9, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i58a14eaa9b7a59e0(cx, fp.wrapping_add(3072), v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = sx64(a4);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i207b958cb5676a88(cx, fp.wrapping_add(3072), v46, a1, 2u32, splat64(v51 as u64), v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = i81d8b5a151d6ddd9(cx, fp.wrapping_add(3072), v46, a0, a1, v24, a6);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = i6203f065e4d87954(cx, fp.wrapping_add(3072), v71, a0, a5, v24);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `ch_rangeable`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifefdd31fc52bb83e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v34: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v51: bool;
	let mut v54: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v60: bool;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((a1.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v14 == 2u32);
		if v23 {
			v28 = v23;
			break 'b3;
		} else {
			v26 = (v14 == 1u32);
			v28 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v28 {
			v31 = (((v18 & 255u32)) == 255u32);
			v34 = v31;
			break 'b6;
		} else {
			v34 = v28;
			break 'b6;
		}
	}
	'b9: {
		if v34 {
			v38 = (((v18.wrapping_shr(8u32 as u32) & 255u32)) != 2u32);
			v41 = v38;
			break 'b9;
		} else {
			v41 = v34;
			break 'b9;
		}
	}
	'b12: {
		if v41 {
			v45 = (((v18.wrapping_shr(16u32 as u32) & 1u32)) == 0u32);
			v48 = v45;
			break 'b12;
		} else {
			v48 = v41;
			break 'b12;
		}
	}
	'b15: {
		if v48 {
			v51 = (((v18 & 536870912u32)) == 0u32);
			v54 = v51;
			break 'b15;
		} else {
			v54 = v48;
			break 'b15;
		}
	}
	'b18: {
		if v54 {
			v56 = (v22.count_ones() as u32);
			v57 = (v56 <= 2u32);
			v60 = v57;
			break 'b18;
		} else {
			v60 = v54;
			break 'b18;
		}
	}
	return v60;
}

/// `wv_xv`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeff14bf358387b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(280u64) as u64)) as *const u32).read_unaligned();
		v26 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v27 = add_r(a1, splat(v26 as u32));
		v30 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v27), 1);
		v32 = ceq_r(v30, splat(1u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i7128a8726a736259(cx, fp.wrapping_add(10752), v33, a0, a2);
			v37 = i7588f84b854ea054(cx, fp.wrapping_add(10752), v33, a0, v17, v19, v21, v23, v36);
			(v40, v41) = (v33, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = id2b71fc862ad5972(cx, fp.wrapping_add(10752), v42, a0, v27);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff017e3ff7a3ae55(cx: Cx) {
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
	ic33fa42c013971aa(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff3a2f28ec3a198b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((fp as u64).wrapping_add(2816), 4);
		zrow((fp as u64).wrapping_add(2816), &v1, 8);
		{ let v = splat(v15 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v27 = fla((fp as u64).wrapping_add(2944), 4);
		{ let v = splat(v17 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = idd28de8126991cb4(cx, fp.wrapping_add(4096), v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						{ let v = v43; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v40, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v45 = fla((fp as u64).wrapping_add(3584), 4);
						cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = ia820964ccb124660(cx, fp.wrapping_add(5632), v50, v23, 0u32, v37, 4u32, 0u64);
					{ let v = add_r(splat(v15 as u32), (lo::<1, 2>(v53))); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v50, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v58 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v59 = ia820964ccb124660(cx, fp.wrapping_add(5632), v50, v23, 0u32, v37, 2u32, 0u64);
					{ let v = add_r(v58, (lo::<1, 2>(v59))); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v50, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v64 = fla((fp as u64).wrapping_add(3584), 4);
					cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((fp as u64).wrapping_add(3584), 4);
	cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff50dc1d30e9ae63(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i52863dab396ef593(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff52be7c0472cf34(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u32;
	let mut v124: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v121: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(22016), v10);
	v56 = (fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = if762121b01fc084b(cx, fp.wrapping_add(22016), v10, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(22016), v10, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v10, v97);
			v99 = bic_r(v10, v98);
			v100 = any(&v99);
			if v100 {
				'b14: {
					v103 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = icf4e1a1928d3c175(cx, fp.wrapping_add(22016), v99, v53, v103);
					v106 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = icf4e1a1928d3c175(cx, fp.wrapping_add(22016), v99, v53, v106);
					v109 = (((v104.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v111 = 336u32.wrapping_add(1704u32.wrapping_mul(v109));
					if v100 {
						if ((0u32 < v109)) {
							(v114, v115) = (0u32, 0u32);
							'l15: loop {
								'b18: {
									v121 = (((v107.wrapping_add(((336u32.wrapping_add(1704u32.wrapping_mul(v114)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v121 != 0u32)) {
										(((v107.wrapping_add(((v111.wrapping_add(4u32.wrapping_mul(v115)) as u64))) as u64)) as *mut u32).write_unaligned(v114);
										v142 = v115.wrapping_add(1u32);
										v145 = v142;
										break 'b18;
									} else {
										v145 = v115;
										break 'b18;
									}
								}
								if v100 {
									v147 = v114.wrapping_add(1u32);
									if v100 {
										if ((v147 < v109)) {
											(v114, v115) = (v147, v145);
											continue 'l15;
										} else {
											v124 = v145;
											break 'b14;
										}
									} else {
										v124 = v145;
										break 'b14;
									}
								} else {
									v124 = v145;
									break 'b14;
								}
							}
						} else {
							v124 = 0u32;
							break 'b14;
						}
					} else {
						v124 = 0u32;
						break 'b14;
					}
				}
				(((v107.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v124);
				(((v107.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v107.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v109);
				return ;
			} else {
				return ;
			}
		}
	}
}

