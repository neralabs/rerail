//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib96ac5d6a10b69d7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v138: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v169: bool;
	let mut v201: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v213: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v273: R<2>;
	let mut v252: bool;
	let mut v264: R<2>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v367: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v330: R<2>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v339: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v355: R<2>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v378: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v394: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v408: R<2>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v368: R<2>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v447: bool;
	let mut v452: R<1>;
	let mut v453: R<2>;
	let mut v457: R<2>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v493: R<2>;
	let mut v497: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v542: R<2>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<2>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v557: R<2>;
	let mut v561: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = 0u64;
		v35 = (l64(a0)[first(&v8) & 15] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v8, v37);
		v39 = any(&v38);
		if v39 {
			v41 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v44 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v8);
			v48 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v49 = cat_w(v48, R([vdupq_n_u32(0); 1]));
			v53 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v57 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v48, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
			v61 = cne_r(and_r(ge64(v49, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v62 = bic_r(v8, v61);
			v63 = bsl_w(v62, v57, splat64(18446744073709551615u64 as u64));
			v67 = cne_r(and_r(ceq_r(v44, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
			v68 = and_r(v8, v67);
			v69 = bic_r(v8, v67);
			v70 = bsl_w(v68, v53, splat64(0u64 as u64));
			v71 = any(&v69);
			if v71 {
				'b8: {
					v77 = add_r(a1, splat(48u32 as u32));
					v80 = lda_u32(add64(a0, cat_w(v77, R([vdupq_n_u32(0); 1]))), v69);
					v82 = v80;
					v83 = (18446744073709551608u64 as u32);
					v84 = and_r(v77, splat(v83 as u32));
					v87 = bsl_r(v69, add_r(v84, mul_r(v82, splat(8u32 as u32))), splat(0u32 as u32));
					v91 = cne_r(and_r(ceq_r(v44, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v92 = and_r(v69, v91);
					v93 = bic_r(v69, v91);
					v94 = any(&v92);
					if v94 {
						v97 = mul64(v41, v49);
						v99 = lo::<1, 2>(shr64(v97, (6u64 as u32) % 64));
						v101 = and_r((lo::<1, 2>(v97)), splat(63u32 as u32));
						v103 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v106 = lda_u64(add64(a0, cat_w(v103, R([vdupq_n_u32(0); 1]))), v92);
						v110 = lda_u64(add64(a0, cat_w(add_r(v103, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
						v113 = shrv64(v106, and_r(lo::<1, 2>(cat_w(and_r(v101, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v114 = shl64(v110, (1u64 as u32) % 64);
						v122 = bsl_w(v92, add64(v53, and_r(orr_r(v113, shlv64(v114, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v101), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63)), splat64(0u64 as u64));
						v125 = v122;
						break 'b8;
					} else {
						v125 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				'b13: {
					v126 = any(&v93);
					if v126 {
						'b16: {
							v131 = cne_r(and_r(ceq_r(v44, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v132 = and_r(v93, v131);
							v133 = bic_r(v93, v131);
							v134 = any(&v132);
							if v134 {
								'b17: {
									v143 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v132);
									v147 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v132);
									v148 = bsl_w(v132, v147, splat64(0u64 as u64));
									v151 = sar64(v143, ((16i64 as i64) as u32) % 64);
									v152 = and_r(v143, splat64(65535u64 as u64));
									v153 = mul64(v41, v151);
									v157 = bsl_w(v132, add64(v153, shr64(mul64(v41, v152), (16u64 as u32) % 64)), splat64(0u64 as u64));
									v159 = and_r(eq64(v49, splat64(0u64 as u64)), splat(1));
									v161 = bsl_w(v132, mul64(v41, v49), splat64(0u64 as u64));
									v163 = cne_r(v159, splat((0i64 as i32) as u32));
									v164 = bic_r(v132, v163);
									v165 = any(&v164);
									if v165 {
										v172 = lo::<1, 2>(shr64(v161, (6u64 as u32) % 64));
										v174 = and_r((lo::<1, 2>(v161)), splat(63u32 as u32));
										v176 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v179 = lda_u64(add64(a0, cat_w(v176, R([vdupq_n_u32(0); 1]))), v164);
										v183 = lda_u64(add64(a0, cat_w(add_r(v176, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v164);
										v186 = shrv64(v179, and_r(lo::<1, 2>(cat_w(and_r(v174, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
										v187 = shl64(v183, (1u64 as u32) % 64);
										v194 = bsl_w(v164, and_r(orr_r(v186, shlv64(v187, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v174), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63), splat64(0u64 as u64));
										v197 = v194;
										break 'b17;
									} else {
										v197 = splat64(0u64 as u64);
										break 'b17;
									}
								}
								v201 = bsl_w(v132, add64(add64(add64(v53, v157), v148), v197), splat64(0u64 as u64));
								v168 = v201;
								break 'b16;
							} else {
								v168 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						'b22: {
							v169 = any(&v133);
							if v169 {
								'b25: {
									v206 = cne_r(and_r(ceq_r(v44, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
									v207 = and_r(v133, v206);
									v208 = bic_r(v133, v206);
									v209 = any(&v207);
									if v209 {
										'b27: {
											v218 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v207);
											v220 = bsl_w(v207, cat_w(v218, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
											v225 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v220)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v229 = cne_r(and_r(ge64(v220, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v230 = bic_r(v207, v229);
											v232 = bsl_w(v207, bsl_w(v230, v225, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v236 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v207);
											v237 = cat_w(v236, R([vdupq_n_u32(0); 1]));
											v238 = add_r(a1, splat(56u32 as u32));
											v241 = lda_u32(add64(a0, cat_w(v238, R([vdupq_n_u32(0); 1]))), v207);
											v243 = v241;
											v244 = and_r(v238, splat(v83 as u32));
											v247 = bsl_r(v207, add_r(v244, mul_r(v243, splat(8u32 as u32))), splat(0u32 as u32));
											v248 = bsl_w(v207, v237, splat64(0u64 as u64));
											if v209 {
												(v254, v255, v256, v257, v258, v259, v260, v261, v262) = (v207, v248, splat64(0u64 as u64), splat64(0u64 as u64), splat(v14 as u32), splat64(v15 as u64), splat64(v15 as u64), splat64(0u64 as u64), v12);
												'l26: loop {
													'b37: {
														v264 = bsl_w(v254, sub64(v255, v256), v257);
														v268 = cne_r(and_r(lt64(splat64(1u64 as u64), v264), splat(1)), splat((0i64 as i32) as u32));
														v269 = and_r(v254, v268);
														v270 = bic_r(v254, v268);
														v271 = any(&v269);
														if v271 {
															v278 = add64(v256, shr64(v264, (1u64 as u32) % 64));
															v279 = mul64(v278, v220);
															v281 = lo::<1, 2>(shr64(v279, (6u64 as u32) % 64));
															v283 = and_r((lo::<1, 2>(v279)), splat(63u32 as u32));
															v285 = bsl_r(v269, R(core::array::from_fn(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v258);
															v286 = add_r(v247, v285);
															v289 = lda_u64(add64(a0, cat_w(v286, R([vdupq_n_u32(0); 1]))), v269);
															v293 = lda_u64(add64(a0, cat_w(add_r(v286, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v269);
															v296 = shrv64(v289, and_r(lo::<1, 2>(cat_w(and_r(v283, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
															v297 = shl64(v293, (1u64 as u32) % 64);
															v307 = cne_r(and_r(ge64(v41, and_r(orr_r(v296, shlv64(v297, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v283), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v232)), splat(1)), splat((0i64 as i32) as u32));
															v308 = and_r(v269, v307);
															v309 = bic_r(v269, v307);
															v311 = bsl_w(v309, v256, bsl_w(v308, v278, v259));
															v313 = bsl_w(v309, v278, bsl_w(v308, v255, v260));
															v314 = bsl_w(v269, v311, v256);
															v315 = bsl_w(v269, v313, v255);
															(v318, v319, v320, v321, v322) = (v314, v315, v285, v311, v313);
															break 'b37;
														} else {
															(v318, v319, v320, v321, v322) = (v256, v255, v258, v259, v260);
															break 'b37;
														}
													}
													v323 = bsl_w(v270, v318, v261);
													v324 = orr_r(v262, v270);
													v325 = bic_r(v254, v324);
													v326 = any(&v325);
													if v326 {
														(v254, v255, v256, v257, v258, v259, v260, v261, v262) = (v325, v319, v318, v264, v320, v321, v322, v323, v324);
														continue 'l26;
													} else {
														v273 = v323;
														break 'b27;
													}
												}
											} else {
												v273 = splat64(0u64 as u64);
												break 'b27;
											}
										}
										if v209 {
											v330 = mul64(v273, v49);
											v332 = lo::<1, 2>(shr64(v330, (6u64 as u32) % 64));
											v334 = and_r((lo::<1, 2>(v330)), splat(63u32 as u32));
											v336 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v332.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v339 = lda_u64(add64(a0, cat_w(v336, R([vdupq_n_u32(0); 1]))), v207);
											v343 = lda_u64(add64(a0, cat_w(add_r(v336, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v207);
											v346 = shrv64(v339, and_r(lo::<1, 2>(cat_w(and_r(v334, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v347 = shl64(v343, (1u64 as u32) % 64);
											v355 = bsl_w(v207, add64(v53, and_r(orr_r(v346, shlv64(v347, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v334), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63)), splat64(0u64 as u64));
											v251 = v355;
											break 'b25;
										} else {
											v251 = splat64(0u64 as u64);
											break 'b25;
										}
									} else {
										v251 = splat64(0u64 as u64);
										break 'b25;
									}
								}
								'b36: {
									v252 = any(&v208);
									if v252 {
										'b38: {
											v361 = cne_r(and_r(ceq_r(v44, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
											v362 = and_r(v208, v361);
											v363 = bic_r(v208, v361);
											v364 = any(&v362);
											if v364 {
												v373 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v362);
												v374 = cat_w(v373, R([vdupq_n_u32(0); 1]));
												v378 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v373, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v382 = cne_r(and_r(ge64(v374, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v383 = bic_r(v362, v382);
												v384 = bsl_w(v383, v378, splat64(18446744073709551615u64 as u64));
												v385 = mul64(v41, v374);
												v387 = lo::<1, 2>(shr64(v385, (6u64 as u32) % 64));
												v389 = and_r((lo::<1, 2>(v385)), splat(63u32 as u32));
												v391 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v387.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v394 = lda_u64(add64(a0, cat_w(v391, R([vdupq_n_u32(0); 1]))), v362);
												v398 = lda_u64(add64(a0, cat_w(add_r(v391, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v362);
												v401 = shrv64(v394, and_r(lo::<1, 2>(cat_w(and_r(v389, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v402 = shl64(v398, (1u64 as u32) % 64);
												v408 = and_r(orr_r(v401, shlv64(v402, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v389), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v384);
												v409 = add_r(a1, splat(56u32 as u32));
												v412 = lda_u32(add64(a0, cat_w(v409, R([vdupq_n_u32(0); 1]))), v362);
												v414 = v412;
												v415 = and_r(v409, splat(v83 as u32));
												v417 = add_r(v415, mul_r(v414, splat(8u32 as u32)));
												v418 = mul64(v408, v49);
												v420 = lo::<1, 2>(shr64(v418, (6u64 as u32) % 64));
												v422 = and_r((lo::<1, 2>(v418)), splat(63u32 as u32));
												v424 = add_r(v417, R(core::array::from_fn(|r| vshlq_u32(v420.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v427 = lda_u64(add64(a0, cat_w(v424, R([vdupq_n_u32(0); 1]))), v362);
												v431 = lda_u64(add64(a0, cat_w(add_r(v424, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v362);
												v434 = shrv64(v427, and_r(lo::<1, 2>(cat_w(and_r(v422, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v435 = shl64(v431, (1u64 as u32) % 64);
												v443 = bsl_w(v362, add64(v53, and_r(orr_r(v434, shlv64(v435, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v422), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63)), splat64(0u64 as u64));
												v446 = v443;
												break 'b38;
											} else {
												v446 = splat64(0u64 as u64);
												break 'b38;
											}
										}
										'b43: {
											v447 = any(&v363);
											if v447 {
												v452 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v453 = cat_w(v452, R([vdupq_n_u32(0); 1]));
												v457 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v452, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v461 = cne_r(and_r(ge64(v453, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v462 = bic_r(v363, v461);
												v463 = bsl_w(v462, v457, splat64(18446744073709551615u64 as u64));
												v467 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v468 = cat_w(v467, R([vdupq_n_u32(0); 1]));
												v469 = add_r(a1, splat(56u32 as u32));
												v472 = lda_u32(add64(a0, cat_w(v469, R([vdupq_n_u32(0); 1]))), v363);
												v474 = v472;
												v475 = and_r(v469, splat(v83 as u32));
												v477 = add_r(v475, mul_r(v474, splat(8u32 as u32)));
												v482 = shl64(add64(shr64(add64(mul64(v468, v49), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v483 = shr64(v41, (7u64 as u32) % 64);
												v484 = mul64(v483, v49);
												v486 = lo::<1, 2>(shr64(v484, (6u64 as u32) % 64));
												v488 = and_r((lo::<1, 2>(v484)), splat(63u32 as u32));
												v490 = add_r(v477, R(core::array::from_fn(|r| vshlq_u32(v486.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v493 = lda_u64(add64(a0, cat_w(v490, R([vdupq_n_u32(0); 1]))), v363);
												v497 = lda_u64(add64(a0, cat_w(add_r(v490, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v500 = shrv64(v493, and_r(lo::<1, 2>(cat_w(and_r(v488, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v501 = shl64(v497, (1u64 as u32) % 64);
												v507 = and_r(orr_r(v500, shlv64(v501, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v488), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63);
												v509 = add64(v482, mul64(v483, v453));
												v511 = lo::<1, 2>(shr64(v509, (6u64 as u32) % 64));
												v513 = and_r((lo::<1, 2>(v509)), splat(63u32 as u32));
												v515 = add_r(v477, R(core::array::from_fn(|r| vshlq_u32(v511.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v518 = lda_u64(add64(a0, cat_w(v515, R([vdupq_n_u32(0); 1]))), v363);
												v522 = lda_u64(add64(a0, cat_w(add_r(v515, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v525 = shrv64(v518, and_r(lo::<1, 2>(cat_w(and_r(v513, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v526 = shl64(v522, (1u64 as u32) % 64);
												v532 = and_r(orr_r(v525, shlv64(v526, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v513), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v463);
												v533 = and_r(v532, splat64(127u64 as u64));
												v534 = shr64(v532, (7u64 as u32) % 64);
												v537 = add64(v534, mul64(and_r(v41, splat64(127u64 as u64)), v533));
												v542 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v533)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v546 = cne_r(and_r(ge64(v533, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v547 = bic_r(v363, v546);
												v548 = bsl_w(v547, v542, splat64(18446744073709551615u64 as u64));
												v550 = lo::<1, 2>(shr64(v537, (6u64 as u32) % 64));
												v552 = and_r((lo::<1, 2>(v537)), splat(63u32 as u32));
												v554 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v550.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v557 = lda_u64(add64(a0, cat_w(v554, R([vdupq_n_u32(0); 1]))), v363);
												v561 = lda_u64(add64(a0, cat_w(add_r(v554, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v564 = shrv64(v557, and_r(lo::<1, 2>(cat_w(and_r(v552, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v565 = shl64(v561, (1u64 as u32) % 64);
												v571 = and_r(orr_r(v564, shlv64(v565, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v552), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v548);
												v574 = bsl_w(v363, add64(add64(v53, v507), v571), v446);
												v577 = v574;
												break 'b43;
											} else {
												v577 = v446;
												break 'b43;
											}
										}
										v578 = bsl_w(v208, v577, v251);
										v367 = v578;
										break 'b36;
									} else {
										v367 = v251;
										break 'b36;
									}
								}
								v368 = bsl_w(v133, v367, v168);
								v212 = v368;
								break 'b22;
							} else {
								v212 = v168;
								break 'b22;
							}
						}
						v213 = bsl_w(v93, v212, v125);
						v137 = v213;
						break 'b13;
					} else {
						v137 = v125;
						break 'b13;
					}
				}
				v138 = bsl_w(v69, v137, v70);
				v75 = v138;
				break 'b5;
			} else {
				v75 = v70;
				break 'b5;
			}
		} else {
			v73 = i0cea48b05781b5c0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v35, a1, a2);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib97d8be3b8dde42b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v178: bool;
	let mut v168: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v180: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v208: bool;
	let mut v333: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v322: R<1>;
	let mut v326: R<1>;
	let mut v425: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v32 = add64(a0, splat64(328u64 as u64));
	v33 = lda_u32(v32, v6);
	v34 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = lda_u32(v32, v6);
	v36 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v37 = add64(a0, splat64(240u64 as u64));
	v39 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v40 = iad8e8431316ce06d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v37, v39, v34);
	v42 = ceq_r(v40, splat(0u32 as u32));
	v43 = and_r(v6, v42);
	v44 = bic_r(v6, v43);
	v45 = any(&v44);
	if v45 {
		'b5: {
			v47 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v49 = lda_u32(add64(a0, splat64(312u64 as u64)), v44);
			v51 = ceq_r(v49, splat(2u32 as u32));
			v52 = bic_r(v44, v51);
			v53 = mul_r(v36, splat(128u32 as u32));
			v55 = bsl_r(v52, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v56 = fla((cx.fp as u64).wrapping_add(13312), 32);
			v57 = (l64(v37)[first(&v44) & 15] as u64);
			v59 = eq64(v37, splat64(v57 as u64));
			v60 = bic_r(v44, v59);
			v61 = any(&v60);
			if v61 {
				i9acc581e0e096568(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, v37, v34, splat(0u32 as u32), v55);
				v65 = fla((cx.fp as u64).wrapping_add(41984), 32);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v44, 32);
				break 'b5;
			} else {
				i58868a6664eb1dfb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, v57, v34, 0u32, v55);
				v69 = fla((cx.fp as u64).wrapping_add(41984), 32);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v44, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v44, 32);
			v73 = fla((cx.fp as u64).wrapping_add(12304), 32);
			v74 = ld_u32(((cx.fp as u64).wrapping_add(12304)) as *const u8, iota(0), 32);
			v75 = sub_r(v53, v74);
			v76 = fla((cx.fp as u64).wrapping_add(12308), 32);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v78 = add_r(v75, splat(128u32 as u32));
			v80 = clt_r(v77, v78);
			v81 = bic_r(v44, v80);
			v82 = bsl_r(v81, v78, v77);
			v83 = ceq_r(v40, splat(6u32 as u32));
			v84 = i3aa34900d554d90a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, splat(0u32 as u32));
			v85 = ia781f3a26891dda8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, splat(0u32 as u32), v83);
			v86 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v88 = i3aa34900d554d90a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v86, splat(1u32 as u32)));
			v89 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v91 = ia781f3a26891dda8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v89, splat(1u32 as u32)), v83);
			v92 = cgt_r(v75, splat(0u32 as u32));
			v93 = v92;
			v94 = and_r(v44, v93);
			v95 = bic_r(v44, v93);
			v96 = any(&v94);
			if v96 {
				v99 = i3aa34900d554d90a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v94, a0, v47, sub_r(v75, splat(1u32 as u32)));
				v102 = v99;
				break 'b8;
			} else {
				v102 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v103 = bsl_w(v95, splat64((0i64 as i64) as u64), v102);
			if v96 {
				v106 = ia781f3a26891dda8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v94, a0, v47, sub_r(v75, splat(1u32 as u32)), v83);
				v109 = v106;
				break 'b11;
			} else {
				v109 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v110 = bsl_w(v95, splat64((0i64 as i64) as u64), v109);
		(v112, v113) = (v44, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v114 = any(&v112);
				if v114 {
					v117 = clt_r(v113, v40);
					v118 = and_r(v112, v117);
					v119 = any(&v118);
					if v119 {
						v122 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v123 = cat_w(v113, R([vdupq_n_u32(0); 1]));
						v124 = mul64(v123, splat64(8u64 as u64));
						v125 = add64(v122, v124);
						v126 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v118, v113, v84, v85);
						sta_u64(v125, v118, v126);
						v128 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v129 = add64(v128, v124);
						v130 = lda_u64(v125, v118);
						v131 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v118, v113, v88, v91);
						v132 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
						v133 = ie33903d831e780bb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v118, v130, v131, v132);
						sta_u64(v129, v118, v133);
						v135 = fla((cx.fp as u64).wrapping_add(18176), 48);
						sta_u64(add64(v135, v124), v118, splat64((9223372036854775807i64 as i64) as u64));
						v138 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v139 = add64(v138, v124);
						v140 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v139, v118, splat64(v140 as u64));
						v142 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v143 = add64(v142, v124);
						v144 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v118, v113, v103, v110);
						sta_u64(v143, v118, v144);
						v146 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v147 = add64(v146, v124);
						sta_u64(v147, v118, splat64(((!0u64)) as u64));
						v150 = fla((cx.fp as u64).wrapping_add(25856), 48);
						sta_u64(add64(v150, v124), v118, splat64((9223372036854775807i64 as i64) as u64));
						v153 = fla((cx.fp as u64).wrapping_add(24320), 48);
						sta_u64(add64(v153, v124), v118, splat64(0u64 as u64));
						v156 = fla((cx.fp as u64).wrapping_add(27392), 48);
						sta_u64(add64(v156, v124), v118, splat64(v140 as u64));
						v159 = fla((cx.fp as u64).wrapping_add(28928), 24);
						sta_u32(add64(v159, mul64(v123, splat64(4u64 as u64))), v118, splat(0u32 as u32));
						v163 = bic_r(v118, v43);
						v164 = any(&v163);
						if v164 {
							v168 = bsl_r(v163, add_r(v113, splat(1u32 as u32)), v113);
							(v112, v113) = (v163, v168);
							continue 'l12;
						} else {
							(v171, v172, v173, v174, v175, v176, v177) = (v44, v75, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v92, splat(v10 as u32));
							break 'b17;
						}
					} else {
						(v171, v172, v173, v174, v175, v176, v177) = (v44, v75, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v92, splat(v10 as u32));
						break 'b17;
					}
				} else {
					(v171, v172, v173, v174, v175, v176, v177) = (v44, v75, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v92, splat(v10 as u32));
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v178 = any(&v171);
					if v178 {
						v183 = clt_r(v172, v82);
						v184 = and_r(v171, v183);
						v185 = any(&v184);
						if v185 {
							v188 = i3aa34900d554d90a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v184, a0, v47, v172);
							v189 = ia781f3a26891dda8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v184, a0, v47, v172, v83);
							v190 = v188;
							v193 = sub64(v190, v189);
							v194 = eor_r(v188, v189);
							v200 = bsl_r(v184, orr_r(v173, and_r(v83, lt64s(and_r(v194, eor_r(v188, v193)), splat64((0i64 as i64) as u64)))), v173);
							(v203, v204, v205, v206, v207) = (v184, splat(0u32 as u32), v174, v175, v177);
							'l25: loop {
								'b33: {
									v208 = any(&v203);
									if v208 {
										v218 = clt_r(v204, v40);
										v219 = and_r(v203, v218);
										v220 = any(&v219);
										if v220 {
											v223 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v204, v188, v189);
											v224 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v225 = cat_w(v204, R([vdupq_n_u32(0); 1]));
											v226 = mul64(v225, splat64(8u64 as u64));
											v227 = add64(v224, v226);
											v228 = lda_u64(v227, v219);
											v230 = lt64s(v223, v228);
											v231 = and_r(v219, v230);
											v232 = bic_r(v219, v230);
											v233 = bsl_w(v231, v223, v205);
											v234 = lda_u64(v227, v232);
											v235 = bsl_w(v232, v234, v233);
											sta_u64(v227, v219, v235);
											v237 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v238 = add64(v237, v226);
											v239 = lda_u64(v238, v219);
											v241 = lt64s(v239, v223);
											v242 = and_r(v219, v241);
											v243 = bic_r(v219, v241);
											v244 = bsl_w(v242, v223, v206);
											v245 = lda_u64(v238, v243);
											v246 = bsl_w(v243, v245, v244);
											sta_u64(v238, v219, v246);
											v248 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v250 = add64(v248, mul64(v225, splat64(4u64 as u64)));
											v251 = ceq_r(v176, R([vdupq_n_u32(0); 1]));
											v252 = v251;
											v253 = bic_r(v219, v252);
											v254 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v255 = add64(v254, v226);
											v256 = lda_u64(v255, v253);
											v259 = orr_r(v251, ne64(v223, v256));
											v260 = and_r(v219, v259);
											v261 = bic_r(v219, v259);
											v263 = bsl_r(v261, splat(0u32 as u32), bsl_r(v260, splat(1u32 as u32), v207));
											v264 = lda_u32(v250, v219);
											sta_u32(v250, v219, add_r(v264, v263));
											sta_u64(v255, v219, v223);
											v268 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v269 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v271 = lda_u64(add64(v269, v226), v219);
											v272 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v274 = lda_u64(add64(v272, v226), v219);
											v275 = fla((cx.fp as u64).wrapping_add(33792), 16);
											ia43dc5d3aa87cd5e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v223, v271, v172, v274);
											v277 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v219, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v219, 16);
											v280 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v281 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v282 = add64(v281, v226);
											v283 = lda_u64(v282, v219);
											{ let i = words1(iota(0)); stj_u64(v219, v283, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v285 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v286 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v287 = add64(v286, v226);
											v288 = lda_u64(v287, v219);
											{ let i = words1(iota(0)); stj_u64(v219, v288, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v290 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v291 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v292 = add64(v291, v226);
											v293 = lda_u64(v292, v219);
											{ let i = words1(iota(0)); stj_u64(v219, v293, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v295 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v296 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v297 = add64(v296, v226);
											v298 = lda_u64(v297, v219);
											{ let i = words1(iota(0)); stj_u64(v219, v298, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v300 = fla((cx.fp as u64).wrapping_add(35328), 16);
											if2a88eae280a157c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v280, v268);
											v302 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v219, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v219, 16);
											v305 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i6b6259689c1a1a78(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v290, v268);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v219, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v219, 16);
											v309 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 16);
											sta_u64(v282, v219, v309);
											v311 = ld_u64(((cx.fp as u64).wrapping_add(34312)) as *const u8, iota(0), 16);
											sta_u64(v287, v219, v311);
											v313 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 16);
											sta_u64(v292, v219, v313);
											v315 = ld_u64(((cx.fp as u64).wrapping_add(34824)) as *const u8, iota(0), 16);
											sta_u64(v297, v219, v315);
											v317 = bic_r(v219, v43);
											v318 = any(&v317);
											if v318 {
												v322 = bsl_r(v317, add_r(v204, splat(1u32 as u32)), v204);
												(v203, v204, v205, v206, v207) = (v317, v322, v235, v246, v263);
												continue 'l25;
											} else {
												(v210, v211, v212) = (v235, v246, v263);
												break 'b33;
											}
										} else {
											(v210, v211, v212) = (v205, v206, v207);
											break 'b33;
										}
									} else {
										(v210, v211, v212) = (v205, v206, v207);
										break 'b33;
									}
								}
								v213 = bic_r(v184, v43);
								v214 = bsl_r(v213, splat(if true { u32::MAX } else { 0 }), v176);
								v215 = any(&v213);
								if v215 {
									v326 = bsl_r(v213, add_r(v172, splat(1u32 as u32)), v172);
									(v171, v172, v173, v174, v175, v176, v177) = (v213, v326, v200, v210, v211, v214, v212);
									continue 'l17;
								} else {
									v180 = v200;
									break 'b24;
								}
							}
						} else {
							v180 = v173;
							break 'b24;
						}
					} else {
						v180 = v173;
						break 'b24;
					}
				}
				(v329, v330, v331, v332) = (v44, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
				'l26: loop {
					v333 = any(&v329);
					if v333 {
						v336 = clt_r(v330, v40);
						v337 = and_r(v329, v336);
						v338 = any(&v337);
						if v338 {
							v341 = fla((cx.fp as u64).wrapping_add(36864), 104);
							cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), l64(v37), &v337, 104);
							v343 = fla((cx.fp as u64).wrapping_add(36900), 104);
							v344 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
							v345 = fla((cx.fp as u64).wrapping_add(36952), 104);
							v346 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
							v353 = bsl_r(v337, add_r(v344, mul_r(add_r(mul_r(add_r(mul_r(v34, v346), v36), splat(6u32 as u32)), v330), splat(64u32 as u32))), v331);
							v354 = lda_u64(v37, v337);
							v356 = add64(v354, cat_w(v353, R([vdupq_n_u32(0); 1])));
							v357 = fla((cx.fp as u64).wrapping_add(18176), 48);
							v358 = cat_w(v330, R([vdupq_n_u32(0); 1]));
							v359 = mul64(v358, splat64(8u64 as u64));
							v361 = lda_u64(add64(v357, v359), v337);
							sta_u64(v356, v337, v361);
							v363 = lda_u64(v37, v337);
							v366 = add64(v363, cat_w(add_r(v353, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v367 = fla((cx.fp as u64).wrapping_add(19712), 48);
							v369 = lda_u64(add64(v367, v359), v337);
							sta_u64(v366, v337, v369);
							v371 = lda_u64(v37, v337);
							v374 = add64(v371, cat_w(add_r(v353, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v375 = fla((cx.fp as u64).wrapping_add(22784), 48);
							v377 = lda_u64(add64(v375, v359), v337);
							sta_u64(v374, v337, v377);
							v379 = lda_u64(v37, v337);
							v382 = add64(v379, cat_w(add_r(v353, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
							v383 = fla((cx.fp as u64).wrapping_add(25856), 48);
							v385 = lda_u64(add64(v383, v359), v337);
							sta_u64(v382, v337, v385);
							v387 = lda_u64(v37, v337);
							v390 = add64(v387, cat_w(add_r(v353, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
							v391 = fla((cx.fp as u64).wrapping_add(24320), 48);
							v393 = lda_u64(add64(v391, v359), v337);
							sta_u64(v390, v337, v393);
							v395 = lda_u64(v37, v337);
							v398 = add64(v395, cat_w(add_r(v353, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
							v399 = fla((cx.fp as u64).wrapping_add(27392), 48);
							v401 = lda_u64(add64(v399, v359), v337);
							sta_u64(v398, v337, v401);
							v403 = lda_u64(v37, v337);
							v406 = add64(v403, cat_w(add_r(v353, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
							v407 = fla((cx.fp as u64).wrapping_add(28928), 24);
							v410 = lda_u32(add64(v407, mul64(v358, splat64(4u64 as u64))), v337);
							v413 = and_r(ceq_r(v330, splat(0u32 as u32)), v180);
							v414 = and_r(v337, v413);
							v415 = bic_r(v337, v413);
							v417 = bsl_r(v415, splat(0u32 as u32), bsl_r(v414, splat(65536u32 as u32), v332));
							sta_u32(v406, v337, orr_r(v410, v417));
							v420 = bic_r(v337, v43);
							v421 = any(&v420);
							if v421 {
								v425 = bsl_r(v420, add_r(v330, splat(1u32 as u32)), v330);
								(v329, v330, v331, v332) = (v420, v425, v353, v417);
								continue 'l26;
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
		}
	} else {
		return ;
	}
}

/// `kept_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib97e353840514f17(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v21: i64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v38: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v77: R<2>;
	let mut v63: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v78: R<1>;
	let mut v80: u64;
	let mut v81: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v94: u32;
	let mut v114: R<1>;
	let mut v121: R<1>;
	v2 = k;
	v21 = 0i64;
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 352);
	v25 = fla((cx.fp as u64).wrapping_add(19456), 352);
	if46626dad2edde29(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v23, a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(61440), 352);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(61440), &v2, 352);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19456), &v2, 352);
	v30 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v24);
	(v32, v33, v34, v35) = (v2, v30, splat(0u32 as u32), splat64(v21 as u64));
	'l1: loop {
		'b6: {
			v36 = any(&v32);
			if v36 {
				v41 = cne_r(v33, splat(4294967295u32 as u32));
				v42 = and_r(v32, v41);
				v43 = any(&v42);
				if v43 {
					'b11: {
						v46 = i42dbf7eea0aa0db0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a0, a1, v33);
						v48 = ceq_r(v46, R([vdupq_n_u32(0); 1]));
						v49 = and_r(v42, v48);
						v50 = bic_r(v42, v49);
						v51 = any(&v50);
						if v51 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v51 {
											if ((0u32 < a3)) {
												(v65, v66) = (0u32, v35);
												'l22: loop {
													v67 = add_r(a7, v34);
													v68 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v23, v33);
													v69 = fla((cx.fp as u64).wrapping_add(38656), 80);
													idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v68);
													v71 = fla((cx.fp as u64).wrapping_add(50688), 80);
													cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v50, 80);
													v73 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, v69, v33, splat(v65 as u32));
													v74 = bsl_w(v50, v73, v66);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, splat64(a6 as u64), v67, splat(v65 as u32), v74);
													if v51 {
														v94 = v65.wrapping_add(1u32);
														if v51 {
															if ((v94 < a3)) {
																(v65, v66) = (v94, v74);
																continue 'l22;
															} else {
																v77 = v74;
																break 'b19;
															}
														} else {
															v77 = v74;
															break 'b19;
														}
													} else {
														v77 = v74;
														break 'b19;
													}
												}
											} else {
												v77 = v35;
												break 'b19;
											}
										} else {
											v77 = v35;
											break 'b19;
										}
									}
									v78 = add_r(a7, v34);
									v80 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v81 = mul_r(splat(4u32 as u32), v78);
									{ let i = words1(v81); stj_u32(v50, a5, |j| ((0u64.wrapping_add((v80 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v50, splat64(a6 as u64), v78, a5);
									v62 = v77;
									break 'b14;
								} else {
									v62 = v35;
									break 'b14;
								}
							}
							'b23: {
								v63 = (a8 != 0u64);
								if v63 {
									v104 = bsl_r(v50, ceq_r(a5, splat(a10 as u32)), splat(if v63 { u32::MAX } else { 0 }));
									v107 = v104;
									break 'b23;
								} else {
									v107 = splat(if v63 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v108 = v107;
								v109 = and_r(v50, v108);
								v110 = any(&v109);
								if v110 {
									v114 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v34)));
									{ let i = words1(v114); stj_u64(v109, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v121 = bsl_r(v50, add_r(v34, splat(1u32 as u32)), v34);
							(v57, v58) = (v121, v62);
							break 'b11;
						} else {
							(v57, v58) = (v34, v35);
							break 'b11;
						}
					}
					if v43 {
						v123 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, v24);
						v124 = bsl_r(v42, v123, v33);
						(v32, v33, v34, v35) = (v42, v124, v57, v58);
						continue 'l1;
					} else {
						v38 = v57;
						break 'b6;
					}
				} else {
					v38 = v34;
					break 'b6;
				}
			} else {
				v38 = v34;
				break 'b6;
			}
		}
		return v38;
	}
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib97f7607d206155c(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i2bf4b4d858133042(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v19 = (((v9.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
	return v19;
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

/// `wv_row_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9c9bb9453b3aae0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v28: R<1>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	v1 = k;
	v13 = 0u32;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24, v25) = (v1, splat(0u32 as u32), splat(v13 as u32), v20);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v32 = add_r(a8, splat(8u32 as u32));
				v35 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v32), 1);
				v36 = bsl_r(v22, v35, v24);
				v38 = clt_r(v23, v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v43 = (words1(v23)[first(&v39) & 15] as u32);
					v44 = ia1ff07849b6baecf(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v43);
					v45 = v44;
					v49 = bsl_r(v39, mul_r(eor_r(v25, (lo::<1, 2>(v45))), splat(2246822519u32 as u32)), v25);
					v54 = bsl_r(v39, mul_r(eor_r(v49, (lo::<1, 2>(shr64(v45, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v25);
					if v40 {
						v58 = bsl_r(v39, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23, v24, v25) = (v39, v58, v36, v54);
						continue 'l1;
					} else {
						v28 = v54;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		return eor_r(v28, R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `row_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9cd62a385c954a1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v62: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v3) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v27 = lda_u32(add64(v25, splat64(0u64 as u64)), v3);
			(v33, v34, v35, v36) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(v34, v27);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a1, a2, v34);
							v51 = i0d6a2a73c07f5da5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, a3, v34);
							v53 = ne64(v50, v51);
							v54 = and_r(v46, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v35);
							v56 = orr_r(v36, v54);
							v57 = bic_r(v46, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v39, v40) = (v56, v55);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v3, v39);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i4b79f4fedc344d2c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, a2, a3);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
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

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba0f326581b2ef61(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v133: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v155: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: R<2>;
	let mut v215: u64;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v299: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v446: u32;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v312: u32;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v358: R<1>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v320: R<1>;
	let mut v323: R<2>;
	let mut v366: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v477: u32;
	let mut v478: u64;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v489: R<1>;
	let mut v495: R<1>;
	let mut v501: R<1>;
	let mut v507: R<1>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v515: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<2>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v368: R<1>;
	let mut v370: u32;
	let mut v372: R<2>;
	let mut v377: R<2>;
	let mut v378: i32;
	let mut v382: R<1>;
	let mut v407: bool;
	let mut v403: R<1>;
	let mut v549: R<1>;
	let mut v551: R<2>;
	let mut v556: R<1>;
	let mut v562: R<1>;
	let mut v579: R<1>;
	let mut v583: R<1>;
	let mut v584: R<2>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v398: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v567: u32;
	let mut v568: u64;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v589: bool;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v409: R<1>;
	let mut v412: R<2>;
	let mut v577: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v435: R<1>;
	let mut v601: u32;
	let mut v602: R<2>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v609: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v631: R<1>;
	let mut v633: R<2>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v645: u32;
	let mut v646: u64;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v662: u32;
	let mut v663: u64;
	let mut v664: u32;
	let mut v665: u64;
	let mut v667: u32;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64).wrapping_add(7936);
	v78 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v105 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(16u32) as u32), a28);
			v110 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v105, splat(v110 as u32));
			v112 = v111;
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				'b8: {
					v117 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v118 = (v117 != 0u32);
					if v118 {
						v133 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v129 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v131 = bsl_r(v113, splat(if ((v129 != 0u32)) { u32::MAX } else { 0 }), splat(if v118 { u32::MAX } else { 0 }));
						v133 = v131;
						break 'b8;
					}
				}
				v134 = bsl_r(v113, v133, v111);
				v121 = v134;
				break 'b7;
			} else {
				v121 = v111;
				break 'b7;
			}
		}
		v122 = v121;
		v123 = and_r(v13, v122);
		v124 = bic_r(v13, v123);
		v125 = any(&v124);
		if v125 {
			v137 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v137);
			v140 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v140);
			v143 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v143);
			v146 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v146);
			v149 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v149);
			v152 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v152);
			v154 = v150.wrapping_add(324u64);
			v155 = (((v154 as u64)) as *const u32).read_unaligned();
			v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v155 as u32), v105), splat(3u32 as u32))));
			v162 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v124, v159), 1);
			v165 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v166 = and_r(v124, v165);
			v167 = orr_r(v123, v166);
			v168 = bic_r(v124, v167);
			v169 = any(&v168);
			if v169 {
				v172 = (((v94 as u64)) as *const u32).read_unaligned();
				v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = ie99c940142d1e730(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
				v176 = idf756f110b2eb16d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172, v174);
				v177 = cne_r(v176, splat(4294967295u32 as u32));
				v179 = and_r(v177, cne_r(v176, splat(4294967294u32 as u32)));
				v181 = and_r(v179, cne_r(v176, splat(4294967293u32 as u32)));
				v185 = ceq_r(and_r(v181, cne_r(v176, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v186 = and_r(v168, v185);
				v187 = orr_r(v167, v186);
				v188 = bic_r(v168, v187);
				v189 = any(&v188);
				if v189 {
					'b19: {
						v192 = (((v154 as u64)) as *const u32).read_unaligned();
						v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v105), splat(0u32 as u32))));
						v199 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v188, v196), 1);
						v200 = if767742d7f7ac2e8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, splat64(v138 as u64), v199, splat(v172 as u32));
						v201 = and_r(v162, splat(268435455u32 as u32));
						v202 = add_r(v200, splat(8u32 as u32));
						v205 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v202), 1);
						v206 = fla((cx.fp as u64).wrapping_add(23552), 48);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v208);
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v211);
						v213 = fla((cx.fp as u64).wrapping_add(25088), 48);
						i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32);
						v215 = (cx.fp as u64).wrapping_add(35840);
						cpy(at((cx.fp as u64).wrapping_add(25088), iota(0), 48), [(v215 as u64); 16], &v188, 48);
						cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(25088), &v188, 48);
						v219 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v221 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v224 = add_r(add_r(splat(v221 as u32), mul_r(splat(128u32 as u32), v219)), splat(8u32 as u32));
						v227 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v224), 1);
						v228 = cne_r(v227, splat(0u32 as u32));
						v229 = i14ce35e99201513c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
						v231 = cne_r(v229, splat(4294967295u32 as u32));
						v232 = and_r(v188, v231);
						v233 = any(&v232);
						if v233 {
							v236 = ia5fef9aaf6350f59(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v232, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), splat64(v153 as u64), v105, v172, v174);
							v238 = ceq_r(v236, splat(4294967295u32 as u32));
							v239 = and_r(v232, v238);
							v240 = orr_r(v187, v239);
							v241 = bic_r(v232, v240);
							v242 = any(&v241);
							if v242 {
								'b25: {
									v249 = mul_r(splat(4u32 as u32), v236);
									v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(2u32 as u32))));
									v255 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v252), 1);
									v256 = cat_w(v255, R([vdupq_n_u32(0); 1]));
									v259 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(1u32 as u32))));
									v262 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v259), 1);
									v265 = add64(v256, sx64(v262));
									v266 = cne_r(v201, splat(268435455u32 as u32));
									v269 = and_r(v266, cne_r(v201, splat(268435454u32 as u32)));
									v270 = and_r(v241, v269);
									v271 = any(&v270);
									if v271 {
										v274 = add_r(splat(5u32 as u32), v176);
										v278 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v270, v274), 4);
										v279 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v270, v77, v278);
										(v297, v298) = (v270, splat(0u32 as u32));
										'l24: loop {
											'b36: {
												v299 = any(&v297);
												if v299 {
													v307 = clt_r(v298, v205);
													v308 = and_r(v297, v307);
													v309 = any(&v308);
													if v309 {
														v312 = (words1(v298)[first(&v308) & 15] as u32);
														v313 = ia1ff07849b6baecf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v312);
														iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, v279, v201, v298, v313);
														v315 = bic_r(v308, v240);
														v316 = any(&v315);
														if v316 {
															v320 = bsl_r(v315, add_r(v298, splat(1u32 as u32)), v298);
															(v297, v298) = (v315, v320);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v301 = bic_r(v270, v240);
												v302 = v228;
												v303 = and_r(v301, v302);
												v304 = any(&v303);
												if v304 {
													v323 = i7f8854079e5c88e8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, splat64(v77 as u64), splat64(v138 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v279, v201, v205, v323);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v328 = eq64(v256, splat64((0i64 as i64) as u64));
											v329 = bic_r(v301, v328);
											v331 = bsl_r(v329, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v333 = lda_u64(add64(v279, splat64(600u64 as u64)), v301);
											v338 = add64(v279, add64(v333, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
											v339 = v331;
											sta_u32(v338, v301, v339);
											i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v301, v279, v201, v339);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v284 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(3u32 as u32))));
								v287 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v284), 1);
								v288 = eq64(v256, v265);
								v291 = orr_r(v288, ceq_r(v287, splat(268435455u32 as u32)));
								v292 = and_r(v241, v291);
								v293 = orr_r(v240, v292);
								v294 = bic_r(v241, v293);
								v295 = any(&v294);
								if v295 {
									'b45: {
										v343 = i5431b413c9cfecc1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v294, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
										v344 = add_r(splat(5u32 as u32), v343);
										v348 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v294, v344), 4);
										v349 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v294, v77, v348);
										v351 = lt64s(splat64((0i64 as i64) as u64), v256);
										v352 = and_r(v294, v351);
										v353 = any(&v352);
										if v353 {
											(v364, v365) = (v352, splat(0u32 as u32));
											'l44: loop {
												'b58: {
													v366 = any(&v364);
													if v366 {
														v385 = clt_r(v365, v205);
														v386 = and_r(v364, v385);
														v387 = any(&v386);
														if v387 {
															v390 = (words1(v365)[first(&v386) & 15] as u32);
															v391 = ia1ff07849b6baecf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v386, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v390);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v386, v349, v287, v365, v391);
															v393 = bic_r(v386, v293);
															v394 = any(&v393);
															if v394 {
																v398 = bsl_r(v393, add_r(v365, splat(1u32 as u32)), v365);
																(v364, v365) = (v393, v398);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v368 = bic_r(v352, v293);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v368, v349, v287, v205, v256);
												v370 = ((-1i64 as i32) as u32);
												v372 = lda_u64(add64(v349, splat64(600u64 as u64)), v368);
												v377 = add64(v349, add64(v372, cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1]))));
												v378 = (v370 as i32);
												sta_u32(v377, v368, splat(v378 as u32));
												i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v368, v349, v287, splat(v378 as u32));
												v382 = bsl_r(v368, add_r(v287, splat(1u32 as u32)), v287);
												v358 = v382;
												break 'b45;
											}
										} else {
											v358 = v287;
											break 'b45;
										}
									}
									'b60: {
										v360 = lt64s(splat64((0i64 as i64) as u64), v265);
										v361 = and_r(v294, v360);
										v362 = any(&v361);
										if v362 {
											(v405, v406) = (v361, splat(0u32 as u32));
											'l59: loop {
												'b73: {
													v407 = any(&v405);
													if v407 {
														v422 = clt_r(v406, v205);
														v423 = and_r(v405, v422);
														v424 = any(&v423);
														if v424 {
															v427 = (words1(v406)[first(&v423) & 15] as u32);
															v428 = ia1ff07849b6baecf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v423, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v427);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v423, v349, v358, v406, v428);
															v430 = bic_r(v423, v293);
															v431 = any(&v430);
															if v431 {
																v435 = bsl_r(v430, add_r(v406, splat(1u32 as u32)), v406);
																(v405, v406) = (v430, v435);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v409 = bic_r(v361, v293);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v409, v349, v358, v205, v265);
												v412 = lda_u64(add64(v349, splat64(600u64 as u64)), v409);
												sta_u32(add64(v349, add64(v412, cat_w(mul_r(splat(4u32 as u32), v358), R([vdupq_n_u32(0); 1])))), v409, splat((1i64 as i32) as u32));
												i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v409, v349, v358, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v403 = orr_r(v293, v294);
									v245 = v403;
									break 'b19;
								} else {
									v245 = v293;
									break 'b19;
								}
							} else {
								v245 = v240;
								break 'b19;
							}
						} else {
							v245 = v187;
							break 'b19;
						}
					}
					v246 = bic_r(v188, v245);
					v247 = any(&v246);
					if v247 {
						v439 = ceq_r(v201, splat(268435455u32 as u32));
						v440 = and_r(v246, v439);
						v441 = orr_r(v245, v440);
						v442 = bic_r(v246, v441);
						v443 = any(&v442);
						if v443 {
							'b39: {
								v446 = (((v154 as u64)) as *const u32).read_unaligned();
								v450 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v446 as u32), v105), splat(2u32 as u32))));
								v453 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v442, v450), 1);
								v455 = v453;
								v456 = v228;
								v457 = and_r(v442, v456);
								v458 = fla((cx.fp as u64).wrapping_add(23584), 48);
								v459 = ld_u32(((cx.fp as u64).wrapping_add(23584)) as *const u8, iota(0), 48);
								v461 = and_r(v228, cne_r(v459, splat(0u32 as u32)));
								v462 = v461;
								v463 = and_r(v442, v462);
								v464 = any(&v463);
								if v464 {
									v467 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v468 = i1f5bd5c71e9dffdf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v463, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v467);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v471 = v455;
								v473 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v471.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v474 = and_r(v442, v473);
								v475 = any(&v474);
								if v475 {
									'b61: {
										v477 = (((v207 as u64)) as *const u32).read_unaligned();
										v478 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v474, v77, v477);
										v479 = i4f6217437309996f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v474, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v175);
										v480 = mul_r(splat(8u32 as u32), v201);
										v483 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(0u32 as u32))));
										{ let i = words1(v483); stj_u32(v474, v175, |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v489 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(1u32 as u32))));
										{ let i = words1(v489); stj_u32(v474, v479, |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v495 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(2u32 as u32))));
										{ let i = words1(v495); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v501 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(3u32 as u32))));
										{ let i = words1(v501); stj_u32(v474, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v507 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(4u32 as u32))));
										v509 = add64(splat64(v478 as u64), cat_w(v507, R([vdupq_n_u32(0); 1])));
										v510 = and_r(v474, v462);
										v511 = bic_r(v474, v462);
										v512 = any(&v510);
										if v512 {
											v519 = mul_r(splat(8u32 as u32), v175);
											v522 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v519, splat(2u32 as u32))));
											v525 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v510, v522), 1);
											v528 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v519, splat(1u32 as u32))));
											v531 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v510, v528), 1);
											v532 = sub_r(v531, splat(1u32 as u32));
											v533 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v77 as u64); 16], &v510, 176);
											v535 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v533, v525, v479);
											v536 = fla((cx.fp as u64).wrapping_add(39168), 80);
											i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v533, v535);
											v538 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v510, 80);
											v540 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v536, v479, v532);
											v541 = lo::<1, 2>(v540);
											v544 = v541;
											break 'b61;
										} else {
											v544 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v507); stj_u32(v474, bsl_r(v511, splat(0u32 as u32), v544), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v549 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(5u32 as u32))));
										v551 = add64(splat64(v478 as u64), cat_w(v549, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v549); stj_u32(v474, bsl_r(v511, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v556 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(6u32 as u32))));
										{ let i = words1(v556); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v562 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(7u32 as u32))));
										{ let i = words1(v562); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v512 {
											v567 = (((v210 as u64)) as *const u32).read_unaligned();
											v568 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v510, v77, v567);
											v569 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v571 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i28f14d4816ba6025(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v510, splat64(v77 as u64), splat64(v147 as u64), v206, splat64(v568 as u64), v176, v569, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v571, add_r(v201, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v577 = orr_r(v441, v474);
									v515 = v577;
									break 'b55;
								} else {
									v515 = v441;
									break 'b55;
								}
							}
							v516 = bic_r(v442, v515);
							v517 = any(&v516);
							if v517 {
								v579 = add_r(splat(5u32 as u32), v176);
								v583 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v516, v579), 4);
								v584 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, v77, v583);
								(v587, v588) = (v516, splat(0u32 as u32));
								'l70: loop {
									'b81: {
										v589 = any(&v587);
										if v589 {
											v596 = clt_r(v588, v205);
											v597 = and_r(v587, v596);
											v598 = any(&v597);
											if v598 {
												v601 = (words1(v588)[first(&v597) & 15] as u32);
												v602 = ia1ff07849b6baecf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v601);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, v584, v201, v588, v602);
												v604 = bic_r(v597, v515);
												v605 = any(&v604);
												if v605 {
													v609 = bsl_r(v604, add_r(v588, splat(1u32 as u32)), v588);
													(v587, v588) = (v604, v609);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v591 = and_r(v516, v456);
										v592 = bic_r(v516, v456);
										v593 = any(&v591);
										if v593 {
											v612 = i287876e9a47ae9a0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172, v174);
											v613 = ib7da446fe859332f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), splat64(v153 as u64), v105, v200, v612, v172, v174);
											v616 = v613;
											break 'b86;
										} else {
											v616 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v617 = bsl_r(v592, splat(4294967295u32 as u32), v616);
										if v593 {
											v622 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v617), splat(2u32 as u32))));
											v625 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v591, v622), 1);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v584, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v625), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v631 = v471;
										v633 = lda_u64(add64(v584, splat64(600u64 as u64)), v516);
										v638 = add64(v584, add64(v633, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
										v639 = v631;
										sta_u32(v638, v516, v639);
										i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v516, v584, v201, v639);
										v642 = and_r(v516, v462);
										v643 = any(&v642);
										if v643 {
											v645 = (((v210 as u64)) as *const u32).read_unaligned();
											v646 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, v77, v645);
											v647 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v648 = i4f6217437309996f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v175);
											v649 = cne_r(v648, splat(4294967295u32 as u32));
											v650 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i28f14d4816ba6025(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, splat64(v77 as u64), splat64(v147 as u64), v206, splat64(v646 as u64), v176, v647, v205, v649, orr_r(v650, add_r(v201, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v658 = and_r(v461, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v471.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v659 = and_r(v516, v658);
									v660 = any(&v659);
									if v660 {
										v662 = (((v210 as u64)) as *const u32).read_unaligned();
										v663 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, v77, v662);
										v664 = (((v207 as u64)) as *const u32).read_unaligned();
										v665 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, v77, v664);
										v667 = (((v665.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i334aa10390115afc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, splat64(v663 as u64), splat(v667 as u32), v176, v584, v201);
										return ;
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

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba5a0735457362ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibac287bf207d4039(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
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
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), v42);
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
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibac9e0921cca04fb(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: bool;
	let mut v17: u32;
	let mut v29: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = false;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v29 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8704), 352);
			v22 = fla((cx.fp as u64).wrapping_add(19968), 352);
			i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v17, 0u32, a1, 1u32, a2);
			v24 = fla((cx.fp as u64).wrapping_add(62464), 352);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(62464), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(19968), &v1, 352);
			v27 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v1, v27, splat64(v10 as u64), splat64(v10 as u64), splat(if v15 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v17, v32);
							v48 = fla((cx.fp as u64).wrapping_add(39168), 80);
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v47);
							v50 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v52 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(2u32 as u32));
							v53 = bsl_w(v43, v52, v33);
							v54 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v17, v32);
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v54);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v57 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(3u32 as u32));
							v58 = bsl_w(v43, v57, v34);
							v59 = (!a3);
							if v59 {
								v62 = lt64s(splat64(a4 as u64), v53);
								v63 = eq64(splat64(a4 as u64), v53);
								v67 = bsl_r(v43, orr_r(v62, and_r(v63, lt64s(splat64(a5 as u64), v58))), v35);
								v69 = bsl_r(v43, ceq_r(v67, R([vdupq_n_u32(0); 1])), splat(if v59 { u32::MAX } else { 0 }));
								(v72, v73) = (v69, v67);
								break 'b11;
							} else {
								(v72, v73) = (splat(if v59 { u32::MAX } else { 0 }), v35);
								break 'b11;
							}
						}
						'b16: {
							v74 = v72;
							v75 = and_r(v43, v74);
							v76 = bic_r(v43, v75);
							v77 = any(&v76);
							if v77 {
								'b17: {
									v79 = ceq_r(v36, splat(4294967295u32 as u32));
									v80 = v79;
									v81 = bic_r(v76, v80);
									v82 = any(&v81);
									if v82 {
										v89 = lt64s(v53, v37);
										v90 = eq64(v53, v37);
										v94 = bsl_r(v81, orr_r(v89, and_r(v90, lt64s(v58, v38))), v79);
										v97 = v94;
										break 'b17;
									} else {
										v97 = v79;
										break 'b17;
									}
								}
								v98 = v97;
								v99 = and_r(v76, v98);
								v100 = bsl_r(v99, v32, v36);
								v101 = bsl_w(v99, v53, v37);
								v102 = bsl_w(v99, v58, v38);
								(v85, v86, v87) = (v100, v101, v102);
								break 'b16;
							} else {
								(v85, v86, v87) = (v36, v37, v38);
								break 'b16;
							}
						}
						if v44 {
							v104 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v43, v21);
							v105 = bsl_r(v43, v104, v32);
							(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v105, v53, v58, v73, v85, v86, v87);
							continue 'l4;
						} else {
							v29 = v85;
							break 'b3;
						}
					} else {
						v29 = v36;
						break 'b3;
					}
				} else {
					v29 = v36;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb2886a2e9552024(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u64;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64).wrapping_add(1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64).wrapping_add(1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64).wrapping_add(1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); let b = bits(&v42); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v62 = bsl_r(v57, and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32)), v43);
			if v58 {
				(v42, v43, v44, v45) = (v57, v62, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `atoms_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3286920a987ed7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb5883fa488f4ad4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = ifd3e8c2a9215eed4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb6003859fa024e9(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb85d01645621b28(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i253c10dbddb747fa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb9bd657ad9d6f03(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v14: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v1 = k;
	(v9, v10, v11) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v12 = any(&v9);
			if v12 {
				v17 = clt_r(v10, a1);
				v18 = and_r(v9, v17);
				v19 = any(&v18);
				if v19 {
					v22 = add_r(splat(48u32 as u32), v10);
					v25 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
					v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
					v31 = bsl_w(v18, orr_r(v11, shlv64(v26, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v10), R([vdupq_n_u32(0); 1]))), splat(63)))), v11);
					if v19 {
						v35 = bsl_r(v18, add_r(v10, splat(1u32 as u32)), v10);
						(v9, v10, v11) = (v18, v35, v31);
						continue 'l1;
					} else {
						v14 = v31;
						break 'b6;
					}
				} else {
					v14 = v11;
					break 'b6;
				}
			} else {
				v14 = v11;
				break 'b6;
			}
		}
		return v14;
	}
}

