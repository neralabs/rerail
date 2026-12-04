//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2f4c9184b0915db(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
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
		v35 = (l64(a0)[first(&v8)] as u64);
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
			v73 = i08d805556ce46720(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v35, a1, a2);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3061e4306f5c2a7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v122: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u64(a0, v3);
			v30 = add64(a0, splat64(8u64 as u64));
			v31 = lda_u32(v30, v3);
			v35 = lda_u32(add64(v29, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v36 = lda_u64(a0, v3);
			v37 = lda_u32(v30, v3);
			v41 = lda_u32(add64(v36, cat_w(add_r(v37, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v42 = add_r(v35, v41);
			v43 = lda_u64(a0, v3);
			v44 = lda_u32(v30, v3);
			v48 = lda_u32(add64(v43, cat_w(add_r(v44, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v49 = lda_u32(v30, v3);
			v50 = add_r(v49, splat(80u32 as u32));
			v53 = and_r(v50, splat(((!7u32)) as u32));
			v54 = lda_u64(a0, v3);
			v57 = lda_u32(add64(v54, cat_w(v50, R([vdupq_n_u32(0); 1]))), v3);
			v60 = add_r(v53, mul_r(v57, splat((8i64 as i32) as u32)));
			v62 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v64 = and_r((lo::<1, 2>(a2)), v48);
			(v70, v71, v72, v73) = (v3, v64, splat(v10 as u32), v7);
			'l3: loop {
				'b9: {
					v74 = lda_u64(a0, v70);
					v76 = add_r(v60, mul_r(splat(8u32 as u32), v71));
					v79 = lda_u32(add64(v74, cat_w(v76, R([vdupq_n_u32(0); 1]))), v70);
					v81 = ceq_r(v79, splat(0u32 as u32));
					v82 = and_r(v70, v81);
					v83 = bsl_r(v82, splat(4294967295u32 as u32), v72);
					v84 = orr_r(v73, v82);
					v85 = bic_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						'b10: {
							v88 = sub_r(v79, splat(1u32 as u32));
							v89 = lda_u64(a0, v85);
							v93 = lda_u32(add64(v89, cat_w(add_r(v76, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v85);
							v94 = ceq_r(v93, v62);
							v96 = and_r(v94, cge_r(v88, v35));
							v98 = and_r(v96, clt_r(v88, v42));
							v99 = v98;
							v100 = and_r(v85, v99);
							v101 = any(&v100);
							if v101 {
								v110 = i96d12ecddc9adced(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v100, a0, sub_r(v88, v35), a1);
								v111 = bsl_r(v100, v110, v98);
								v114 = v111;
								break 'b10;
							} else {
								v114 = v98;
								break 'b10;
							}
						}
						v115 = v114;
						v116 = and_r(v85, v115);
						v117 = bsl_r(v116, v88, v83);
						v118 = orr_r(v84, v116);
						(v104, v105) = (v118, v117);
						break 'b9;
					} else {
						(v104, v105) = (v84, v83);
						break 'b9;
					}
				}
				v106 = bic_r(v70, v104);
				v107 = any(&v106);
				if v107 {
					v122 = bsl_r(v106, and_r(add_r(v71, splat(1u32 as u32)), v48), v71);
					if v107 {
						(v70, v71, v72, v73) = (v106, v122, v105, v104);
						continue 'l3;
					} else {
						v68 = v105;
						break 'b4;
					}
				} else {
					v68 = v105;
					break 'b4;
				}
			}
		} else {
			v66 = iaca327a1eabbc4a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v68 = v66;
			break 'b4;
		}
	}
	return v68;
}

/// `semi_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3183896e9de8951(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>, a4: R<2>) -> R<1> {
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
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a1)[first(&v2)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v2)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = ifb36d6c16e8c4ce8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
			v28 = v27;
			v29 = and_r(v2, v28);
			v30 = bic_r(v2, v29);
			v31 = any(&v30);
			if v31 {
				v37 = ifb36d6c16e8c4ce8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, a2, false, a3, a4);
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
			v33 = i96ba28ce1d538126(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, v15, a2, a3, v20);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3285b150572946f(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	'b5: {
		v6 = k;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = (l64(a3)[first(&v6)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = fla(cx.fp as u64 + 7424, 208);
				v30 = fla(cx.fp as u64 + 14080, 208);
				v31 = any(&v21);
				if v31 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a1, a2, false);
					v38 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v6, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v18, a1, a2, false);
					v42 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v6, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v6, 208);
				v46 = fla(cx.fp as u64 + 20736, 64);
				v47 = a1.wrapping_add(4u64);
				v48 = (((v47 as u64)) as *const u32).read_unaligned();
				v49 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, splat(v48 as u32));
				v50 = fla(cx.fp as u64 + 7628, 208);
				v51 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v52 = fla(cx.fp as u64 + 22784, 64);
				v53 = (l64(v49)[first(&v6)] as u64);
				v55 = eq64(v49, splat64(v53 as u64));
				v56 = bic_r(v6, v55);
				v57 = any(&v56);
				if v57 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v49, v51);
					v60 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v6, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v53, v51);
					v64 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v6, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v6, 64);
			v68 = (((v47 as u64)) as *const u32).read_unaligned();
			v69 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, splat(v68 as u32));
			v70 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v6, 64);
			v72 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v74 = lda_u32(add64(v72, splat64(8u64 as u64)), v6);
			v76 = cne_r(v74, splat(0u32 as u32));
			v77 = and_r(v6, v76);
			v78 = bic_r(v6, v77);
			v79 = any(&v78);
			if v79 {
				'b14: {
					v81 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v78, 64);
					v83 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v85 = lda_u32(add64(v83, splat64(0u64 as u64)), v78);
					v86 = add64(v81, splat64(24u64 as u64));
					v87 = lda_u32(v86, v78);
					v89 = cge_r(v87, v85);
					v90 = and_r(v78, v89);
					v91 = bic_r(v78, v90);
					v92 = any(&v91);
					if v92 {
						v95 = mul_r(splat(16u32 as u32), v87);
						sta_u32(v86, v91, v95);
						v97 = add64(v81, splat64(28u64 as u64));
						v98 = lda_u32(v97, v91);
						sta_u32(v97, v91, eor_r(v98, splat(1u32 as u32)));
						v102 = bsl_r(v91, clt_r(v95, v85), splat(if false { u32::MAX } else { 0 }));
						v105 = v102;
						break 'b14;
					} else {
						v105 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v106 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v107 = fla(cx.fp as u64 + 25600, 216);
					v108 = (l64(v29)[first(&v78)] as u64);
					v110 = eq64(v29, splat64(v108 as u64));
					v111 = bic_r(v78, v110);
					v112 = any(&v111);
					if v112 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v29);
						v115 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b17;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v108);
						v119 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b17;
					}
				}
				'b20: {
					v122 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v123 = fla(cx.fp as u64 + 32512, 216);
					if v112 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v29);
						v126 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b20;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v108);
						v130 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b20;
					}
				}
				'b23: {
					v134 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v135 = add_r(v122, v134);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v78, 64);
					v137 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v139 = lda_u32(add64(v137, splat64(4u64 as u64)), v78);
					v140 = mul_r(v135, v139);
					v141 = add64(v106, splat64(32u64 as u64));
					v142 = lda_u32(v141, v78);
					v144 = cge_r(v142, v140);
					v145 = and_r(v78, v144);
					v146 = bic_r(v78, v145);
					v147 = any(&v146);
					if v147 {
						v149 = mul_r(splat(16u32 as u32), v142);
						sta_u32(v141, v146, v149);
						v151 = add64(v106, splat64(36u64 as u64));
						v152 = lda_u32(v151, v146);
						sta_u32(v151, v146, eor_r(v152, splat(1u32 as u32)));
						v156 = bsl_r(v146, clt_r(v149, v140), splat(if false { u32::MAX } else { 0 }));
						v159 = v156;
						break 'b23;
					} else {
						v159 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v161 = bsl_r(v78, orr_r(v105, v159), splat(if false { u32::MAX } else { 0 }));
				v35 = v161;
				break 'b5;
			} else {
				v35 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v33 = id98c10a776b36c6c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18, a1, a2, v22, a4, a5);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `enc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie334b6bd98c02555(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = fla(cx.fp as u64 + 12288, 352);
		v16 = fla(cx.fp as u64 + 23552, 240);
		i26bac63310e2fd54(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
		v18 = fla(cx.fp as u64 + 59392, 240);
		cpy(at((cx.fp as u64 + 23552), iota(0), 240), at((cx.fp as u64 + 59392), iota(0), 240), &v1, 240);
		cpy(at((cx.fp as u64 + 12288), iota(0), 352), at((cx.fp as u64 + 23552), iota(0), 240), &v1, 240);
		cpy(at((cx.fp as u64 + 12288).wrapping_add(240u64), iota(0), 352), [(a3 as u64); 8], &v1, 104);
		v23 = fla(cx.fp as u64 + 12632, 352);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v1, splat(v30 as u32), |j| (((cx.fp as u64 + 12632)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 31232, 352);
	cpy(at((cx.fp as u64 + 31232), iota(0), 352), at((cx.fp as u64 + 12288), iota(0), 352), &v1, 352);
	return ;
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie33fda22e328997b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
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
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v158: R<2>;
	let mut v162: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<1>;
	let mut v178: u32;
	let mut v182: R<1>;
	let mut v184: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 41472);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ic83a5d3c3daa8ab0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, splat64(v118 as u64), splat64(v124 as u64), splat64(v121 as u64), v85, v125, 5u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				'b15: {
					v135 = fla(cx.fp as u64 + 20736, 48);
					v136 = v71.wrapping_add(24u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
					v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
					v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = fla(cx.fp as u64 + 22272, 48);
					v148 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v149 = bic_r(v131, v148);
					v151 = splat(if ((v141 == v141)) { u32::MAX } else { 0 });
					v152 = bic_r(v131, v151);
					v153 = orr_r(v149, v152);
					v154 = any(&v153);
					if v154 {
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, splat64(v138 as u64), splat64(v141 as u64), 8u32, v143, v145);
						v158 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v131, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v162 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v162 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v131, 48);
				v167 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v167);
				v170 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v170);
				v172 = (((v122 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v172);
				v174 = (((v136 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v174);
				v176 = i00e5965aa3f7d66d(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), splat64(v118 as u64), splat64(v168 as u64), splat64(v171 as u64), splat64(v173 as u64), splat64(v175 as u64), v135, splat64(v121 as u64), v85, v126, 5u32, splat64(0u64 as u64), splat(0u32 as u32));
				v178 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v178 as u32), v85), splat(3u32 as u32))));
				v184 = add64(splat64(v121 as u64), cat_w(v182, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v182); stj_u32(v131, orr_r(splat(1342177280u32 as u32), v176), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie34b483c73ba0e4a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: u32;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v215: R<1>;
	let mut v218: u32;
	let mut v223: u32;
	let mut v225: R<1>;
	let mut v230: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v236: u32;
	let mut v243: u32;
	let mut v251: u32;
	v7 = k;
	v61 = (l64(a3)[first(&v7)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v7, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 40448);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v7, v75);
		v77 = bic_r(v7, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words1(v73)[first(&v77)] as u32);
				v83 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				v141 = fla(cx.fp as u64 + 23808, 176);
				cpy(at((cx.fp as u64 + 23808), iota(0), 176), [(v67 as u64); 8], &v138, 176);
				v144 = lda_u32(add64(v90, splat64(0u64 as u64)), v138);
				v145 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v138, v141, v144);
				v146 = lda_u64(v96, v138);
				v148 = add64(v145, v146);
				v150 = lda_u32(add64(v148, splat64(336u64 as u64)), v138);
				v152 = lda_u32(add64(v148, splat64(332u64 as u64)), v138);
				v154 = clt_r(v150, v152);
				v155 = bic_r(v138, v154);
				v158 = cge_r(v109, bsl_r(v155, v152, v150));
				v159 = and_r(v138, v158);
				v160 = orr_r(v137, v159);
				v161 = bic_r(v138, v160);
				v162 = any(&v161);
				if v162 {
					v165 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(0u32 as u32));
					v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, (lo::<1, 2>(v165)));
					v168 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(1u32 as u32));
					v169 = lo::<1, 2>(v168);
					v170 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(2u32 as u32));
					v171 = lo::<1, 2>(v170);
					v172 = fla(cx.fp as u64 + 20992, 32);
					zro(at((cx.fp as u64 + 20992), iota(0), 32), &v161, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(1779033703u32 as u32), |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v175 = fla(cx.fp as u64 + 20996, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(3144134277u32 as u32), |j| (((cx.fp as u64 + 20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v177 = fla(cx.fp as u64 + 21000, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(1013904242u32 as u32), |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v179 = fla(cx.fp as u64 + 21004, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(2773480762u32 as u32), |j| (((cx.fp as u64 + 21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v181 = fla(cx.fp as u64 + 21008, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(1359893119u32 as u32), |j| (((cx.fp as u64 + 21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v183 = fla(cx.fp as u64 + 21012, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(2600822924u32 as u32), |j| (((cx.fp as u64 + 21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v185 = fla(cx.fp as u64 + 21016, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(528734635u32 as u32), |j| (((cx.fp as u64 + 21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v187 = fla(cx.fp as u64 + 21020, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(1541459225u32 as u32), |j| (((cx.fp as u64 + 21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v191 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v171, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v194, v195) = (v161, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v196 = any(&v194);
							if v196 {
								v203 = clt_r(v195, v191);
								v204 = and_r(v194, v203);
								v205 = any(&v204);
								if v205 {
									v208 = (words1(v195)[first(&v204)] as u32);
									ie36f2924ec5805dd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v204, v172, v167, v169, v171, v208);
									v210 = bic_r(v204, v160);
									v211 = any(&v210);
									if v211 {
										v215 = bsl_r(v210, add_r(v195, splat(1u32 as u32)), v195);
										(v194, v195) = (v210, v215);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						v199 = lda_u32(add64(v90, splat64(12u64 as u64)), v161);
						v200 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, v199);
						if v162 {
							v218 = 0u32;
							'l22: loop {
								'b26: {
									if v162 {
										v223 = 0u32;
										'l25: loop {
											v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v109));
											v230 = add64(v200, cat_w(add_r(add_r(v225, splat(4u32.wrapping_mul(v218) as u32)), splat(v223 as u32)), R([vdupq_n_u32(0); 1])));
											v232 = ((v218 as u64)).wrapping_mul(4u64);
											v234 = ld_u32(((cx.fp as u64 + 20992).wrapping_add((v232 as u64))) as *const u8, iota(0), 32);
											v236 = 24u32.wrapping_sub(8u32.wrapping_mul(v223));
											sta_u8(v230, v161, and_r(R(core::array::from_fn(|r| vshlq_u32(v234.0[r], vdupq_n_s32(-(((v236 as u32) % 32) as i32))))), splat(0xff)));
											if v162 {
												v243 = v223.wrapping_add(1u32);
												if v162 {
													if ((v243 < 4u32)) {
														v223 = v243;
														continue 'l25;
													} else {
														break 'b26;
													}
												} else {
													break 'b26;
												}
											} else {
												break 'b26;
											}
										}
									} else {
										break 'b26;
									}
								}
								if v162 {
									v251 = v218.wrapping_add(1u32);
									if v162 {
										if ((v251 < 8u32)) {
											v218 = v251;
											continue 'l22;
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
		i315f023b1a7b4964(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `delta_instance`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie354262465c08638(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `sha_block`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie36f2924ec5805dd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v11: R<1>;
	let mut v82: u32;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u64;
	let mut v160: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u64;
	let mut v224: u64;
	let mut v226: u64;
	let mut v228: u64;
	let mut v230: u64;
	let mut v232: u64;
	let mut v234: u64;
	let mut v236: u64;
	let mut v238: u64;
	let mut v240: u64;
	let mut v242: u64;
	let mut v244: u64;
	let mut v249: u32;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v262: u32;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v265: u32;
	let mut v268: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v290: R<2>;
	let mut v292: u64;
	let mut v298: u32;
	let mut v306: u32;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v322: u32;
	let mut v325: u64;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v341: u64;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v356: u64;
	let mut v357: R<2>;
	let mut v360: u64;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: u64;
	let mut v368: R<1>;
	let mut v390: u32;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v388: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v425: u64;
	let mut v427: u32;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v477: u32;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	v11 = k;
	v82 = 0u32;
	v106 = (l64(a0)[first(&v11)] as u64);
	v108 = eq64(a0, splat64(v106 as u64));
	v109 = bic_r(v11, v108);
	v110 = (l64(a1)[first(&v11)] as u64);
	v112 = eq64(a1, splat64(v110 as u64));
	v113 = bic_r(v11, v112);
	v114 = orr_r(v109, v113);
	v115 = any(&v114);
	if v115 {
		v117 = (cx.fp as u64 + 1280);
		core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 256);
		(((v117 as u64)) as *mut u32).write_unaligned(1116352408u32);
		v120 = (cx.fp as u64 + 1284);
		(((v120 as u64)) as *mut u32).write_unaligned(1899447441u32);
		v122 = (cx.fp as u64 + 1288);
		(((v122 as u64)) as *mut u32).write_unaligned(3049323471u32);
		v124 = (cx.fp as u64 + 1292);
		(((v124 as u64)) as *mut u32).write_unaligned(3921009573u32);
		v126 = (cx.fp as u64 + 1296);
		(((v126 as u64)) as *mut u32).write_unaligned(961987163u32);
		v128 = (cx.fp as u64 + 1300);
		(((v128 as u64)) as *mut u32).write_unaligned(1508970993u32);
		v130 = (cx.fp as u64 + 1304);
		(((v130 as u64)) as *mut u32).write_unaligned(2453635748u32);
		v132 = (cx.fp as u64 + 1308);
		(((v132 as u64)) as *mut u32).write_unaligned(2870763221u32);
		v134 = (cx.fp as u64 + 1312);
		(((v134 as u64)) as *mut u32).write_unaligned(3624381080u32);
		v136 = (cx.fp as u64 + 1316);
		(((v136 as u64)) as *mut u32).write_unaligned(310598401u32);
		v138 = (cx.fp as u64 + 1320);
		(((v138 as u64)) as *mut u32).write_unaligned(607225278u32);
		v140 = (cx.fp as u64 + 1324);
		(((v140 as u64)) as *mut u32).write_unaligned(1426881987u32);
		v142 = (cx.fp as u64 + 1328);
		(((v142 as u64)) as *mut u32).write_unaligned(1925078388u32);
		v144 = (cx.fp as u64 + 1332);
		(((v144 as u64)) as *mut u32).write_unaligned(2162078206u32);
		v146 = (cx.fp as u64 + 1336);
		(((v146 as u64)) as *mut u32).write_unaligned(2614888103u32);
		v148 = (cx.fp as u64 + 1340);
		(((v148 as u64)) as *mut u32).write_unaligned(3248222580u32);
		v150 = (cx.fp as u64 + 1344);
		(((v150 as u64)) as *mut u32).write_unaligned(3835390401u32);
		v152 = (cx.fp as u64 + 1348);
		(((v152 as u64)) as *mut u32).write_unaligned(4022224774u32);
		v154 = (cx.fp as u64 + 1352);
		(((v154 as u64)) as *mut u32).write_unaligned(264347078u32);
		v156 = (cx.fp as u64 + 1356);
		(((v156 as u64)) as *mut u32).write_unaligned(604807628u32);
		v158 = (cx.fp as u64 + 1360);
		(((v158 as u64)) as *mut u32).write_unaligned(770255983u32);
		v160 = (cx.fp as u64 + 1364);
		(((v160 as u64)) as *mut u32).write_unaligned(1249150122u32);
		v162 = (cx.fp as u64 + 1368);
		(((v162 as u64)) as *mut u32).write_unaligned(1555081692u32);
		v164 = (cx.fp as u64 + 1372);
		(((v164 as u64)) as *mut u32).write_unaligned(1996064986u32);
		v166 = (cx.fp as u64 + 1376);
		(((v166 as u64)) as *mut u32).write_unaligned(2554220882u32);
		v168 = (cx.fp as u64 + 1380);
		(((v168 as u64)) as *mut u32).write_unaligned(2821834349u32);
		v170 = (cx.fp as u64 + 1384);
		(((v170 as u64)) as *mut u32).write_unaligned(2952996808u32);
		v172 = (cx.fp as u64 + 1388);
		(((v172 as u64)) as *mut u32).write_unaligned(3210313671u32);
		v174 = (cx.fp as u64 + 1392);
		(((v174 as u64)) as *mut u32).write_unaligned(3336571891u32);
		v176 = (cx.fp as u64 + 1396);
		(((v176 as u64)) as *mut u32).write_unaligned(3584528711u32);
		v178 = (cx.fp as u64 + 1400);
		(((v178 as u64)) as *mut u32).write_unaligned(113926993u32);
		v180 = (cx.fp as u64 + 1404);
		(((v180 as u64)) as *mut u32).write_unaligned(338241895u32);
		v182 = (cx.fp as u64 + 1408);
		(((v182 as u64)) as *mut u32).write_unaligned(666307205u32);
		v184 = (cx.fp as u64 + 1412);
		(((v184 as u64)) as *mut u32).write_unaligned(773529912u32);
		v186 = (cx.fp as u64 + 1416);
		(((v186 as u64)) as *mut u32).write_unaligned(1294757372u32);
		v188 = (cx.fp as u64 + 1420);
		(((v188 as u64)) as *mut u32).write_unaligned(1396182291u32);
		v190 = (cx.fp as u64 + 1424);
		(((v190 as u64)) as *mut u32).write_unaligned(1695183700u32);
		v192 = (cx.fp as u64 + 1428);
		(((v192 as u64)) as *mut u32).write_unaligned(1986661051u32);
		v194 = (cx.fp as u64 + 1432);
		(((v194 as u64)) as *mut u32).write_unaligned(2177026350u32);
		v196 = (cx.fp as u64 + 1436);
		(((v196 as u64)) as *mut u32).write_unaligned(2456956037u32);
		v198 = (cx.fp as u64 + 1440);
		(((v198 as u64)) as *mut u32).write_unaligned(2730485921u32);
		v200 = (cx.fp as u64 + 1444);
		(((v200 as u64)) as *mut u32).write_unaligned(2820302411u32);
		v202 = (cx.fp as u64 + 1448);
		(((v202 as u64)) as *mut u32).write_unaligned(3259730800u32);
		v204 = (cx.fp as u64 + 1452);
		(((v204 as u64)) as *mut u32).write_unaligned(3345764771u32);
		v206 = (cx.fp as u64 + 1456);
		(((v206 as u64)) as *mut u32).write_unaligned(3516065817u32);
		v208 = (cx.fp as u64 + 1460);
		(((v208 as u64)) as *mut u32).write_unaligned(3600352804u32);
		v210 = (cx.fp as u64 + 1464);
		(((v210 as u64)) as *mut u32).write_unaligned(4094571909u32);
		v212 = (cx.fp as u64 + 1468);
		(((v212 as u64)) as *mut u32).write_unaligned(275423344u32);
		v214 = (cx.fp as u64 + 1472);
		(((v214 as u64)) as *mut u32).write_unaligned(430227734u32);
		v216 = (cx.fp as u64 + 1476);
		(((v216 as u64)) as *mut u32).write_unaligned(506948616u32);
		v218 = (cx.fp as u64 + 1480);
		(((v218 as u64)) as *mut u32).write_unaligned(659060556u32);
		v220 = (cx.fp as u64 + 1484);
		(((v220 as u64)) as *mut u32).write_unaligned(883997877u32);
		v222 = (cx.fp as u64 + 1488);
		(((v222 as u64)) as *mut u32).write_unaligned(958139571u32);
		v224 = (cx.fp as u64 + 1492);
		(((v224 as u64)) as *mut u32).write_unaligned(1322822218u32);
		v226 = (cx.fp as u64 + 1496);
		(((v226 as u64)) as *mut u32).write_unaligned(1537002063u32);
		v228 = (cx.fp as u64 + 1500);
		(((v228 as u64)) as *mut u32).write_unaligned(1747873779u32);
		v230 = (cx.fp as u64 + 1504);
		(((v230 as u64)) as *mut u32).write_unaligned(1955562222u32);
		v232 = (cx.fp as u64 + 1508);
		(((v232 as u64)) as *mut u32).write_unaligned(2024104815u32);
		v234 = (cx.fp as u64 + 1512);
		(((v234 as u64)) as *mut u32).write_unaligned(2227730452u32);
		v236 = (cx.fp as u64 + 1516);
		(((v236 as u64)) as *mut u32).write_unaligned(2361852424u32);
		v238 = (cx.fp as u64 + 1520);
		(((v238 as u64)) as *mut u32).write_unaligned(2428436474u32);
		v240 = (cx.fp as u64 + 1524);
		(((v240 as u64)) as *mut u32).write_unaligned(2756734187u32);
		v242 = (cx.fp as u64 + 1528);
		(((v242 as u64)) as *mut u32).write_unaligned(3204031479u32);
		v244 = (cx.fp as u64 + 1532);
		(((v244 as u64)) as *mut u32).write_unaligned(3329325298u32);
		(v249, v250) = (0u32, splat(v82 as u32));
		'l3: loop {
			'b7: {
				v251 = any(&v11);
				if v251 {
					(v262, v263, v264) = (0u32, v250, splat(0u32 as u32));
					'l6: loop {
						v265 = 64u32.wrapping_mul(a4);
						v268 = v265.wrapping_add(4u32.wrapping_mul(v249)).wrapping_add(v262);
						v270 = clt_r(splat(v268 as u32), a3);
						v271 = and_r(v11, v270);
						v272 = bic_r(v11, v270);
						v276 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v268 as u32)), R([vdupq_n_u32(0); 1]))), v271);
						v278 = bsl_r(v271, v276, v263);
						v280 = ceq_r(splat(v268 as u32), a3);
						v281 = and_r(v272, v280);
						v282 = bic_r(v272, v280);
						v284 = bsl_r(v282, splat(0u32 as u32), bsl_r(v281, splat(128u32 as u32), v278));
						v286 = orr_r(R(core::array::from_fn(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))), v284);
						if v251 {
							v298 = v262.wrapping_add(1u32);
							if v251 {
								if ((v298 < 4u32)) {
									(v262, v263, v264) = (v298, v284, v286);
									continue 'l6;
								} else {
									(v288, v289) = (v286, v284);
									break 'b7;
								}
							} else {
								(v288, v289) = (v286, v284);
								break 'b7;
							}
						} else {
							(v288, v289) = (v286, v284);
							break 'b7;
						}
					}
				} else {
					(v288, v289) = (splat(0u32 as u32), v250);
					break 'b7;
				}
			}
			'b16: {
				v290 = fla(cx.fp as u64 + 9472, 256);
				v292 = ((v249 as u64)).wrapping_mul(4u64);
				{ let i = words1(iota(0)); stj_u32(v11, v288, |j| (((cx.fp as u64 + 9472).wrapping_add((v292 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				if v251 {
					v306 = v249.wrapping_add(1u32);
					if v251 {
						if ((v306 < 16u32)) {
							(v249, v250) = (v306, v289);
							continue 'l3;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				} else {
					break 'b16;
				}
			}
			'b23: {
				v255 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				v258 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v255);
				v259 = and_r(v11, v258);
				v260 = any(&v259);
				if v260 {
					v314 = fla(cx.fp as u64 + 9528, 256);
					{ let i = words1(iota(0)); stj_u32(v259, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9528)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v317 = fla(cx.fp as u64 + 9532, 256);
					{ let i = words1(iota(0)); stj_u32(v259, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9532)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v322 = 16u32;
					break 'b23;
				} else {
					v322 = 16u32;
					break 'b23;
				}
			}
			'l23: loop {
				'b28: {
					v325 = ((v322.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
					v326 = add64(v290, splat64(v325 as u64));
					v327 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v328 = R(core::array::from_fn(|r| vshlq_u32(v327.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
					v330 = orr_r(v328, R(core::array::from_fn(|r| vshlq_u32(v327.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
					v331 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v332 = R(core::array::from_fn(|r| vshlq_u32(v331.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
					v335 = eor_r(v330, orr_r(v332, R(core::array::from_fn(|r| vshlq_u32(v331.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
					v336 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v338 = eor_r(v335, R(core::array::from_fn(|r| vshlq_u32(v336.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
					v341 = ((v322.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
					v342 = add64(v290, splat64(v341 as u64));
					v343 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v344 = R(core::array::from_fn(|r| vshlq_u32(v343.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
					v346 = orr_r(v344, R(core::array::from_fn(|r| vshlq_u32(v343.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
					v347 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v348 = R(core::array::from_fn(|r| vshlq_u32(v347.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
					v351 = eor_r(v346, orr_r(v348, R(core::array::from_fn(|r| vshlq_u32(v347.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
					v352 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v354 = eor_r(v351, R(core::array::from_fn(|r| vshlq_u32(v352.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
					v356 = ((v322 as u64)).wrapping_mul(4u64);
					v357 = add64(v290, splat64(v356 as u64));
					v360 = ((v322.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
					v362 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v360 as u64))) as *const u8, iota(0), 256);
					v363 = add_r(v362, v338);
					v366 = ((v322.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
					v368 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v366 as u64))) as *const u8, iota(0), 256);
					{ let i = words1(iota(0)); stj_u32(v11, add_r(add_r(v363, v368), v354), |j| (((cx.fp as u64 + 9472).wrapping_add((v356 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					if v251 {
						v390 = v322.wrapping_add(1u32);
						if v251 {
							if ((v390 < 64u32)) {
								v322 = v390;
								continue 'l23;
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
				v373 = add64(a0, splat64(0u64 as u64));
				v374 = lda_u32(v373, v11);
				v375 = add64(a0, splat64(4u64 as u64));
				v376 = lda_u32(v375, v11);
				v377 = add64(a0, splat64(8u64 as u64));
				v378 = lda_u32(v377, v11);
				v379 = add64(a0, splat64(12u64 as u64));
				v380 = lda_u32(v379, v11);
				v381 = add64(a0, splat64(16u64 as u64));
				v382 = lda_u32(v381, v11);
				v383 = add64(a0, splat64(20u64 as u64));
				v384 = lda_u32(v383, v11);
				v385 = add64(a0, splat64(24u64 as u64));
				v386 = lda_u32(v385, v11);
				v387 = add64(a0, splat64(28u64 as u64));
				v388 = lda_u32(v387, v11);
				(v398, v399, v400, v401, v402, v403, v404, v405, v406) = (v382, v384, v386, v388, 0u32, v374, v376, v378, v380);
				'l31: loop {
					'b36: {
						v407 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32)))));
						v409 = orr_r(v407, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))))));
						v410 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32)))));
						v413 = eor_r(v409, orr_r(v410, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32)))))));
						v414 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
						v417 = eor_r(v413, orr_r(v414, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32)))))));
						v418 = and_r(v398, v399);
						v421 = eor_r(v418, and_r(mvn_r(v398), v400));
						v423 = add_r(add_r(v401, v417), v421);
						v425 = ((v402 as u64)).wrapping_mul(4u64);
						v427 = (((v117.wrapping_add(v425) as u64)) as *const u32).read_unaligned();
						v428 = add_r(v423, splat(v427 as u32));
						v430 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v425 as u64))) as *const u8, iota(0), 256);
						v431 = add_r(v428, v430);
						v432 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32)))));
						v434 = orr_r(v432, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))))));
						v435 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32)))));
						v438 = eor_r(v434, orr_r(v435, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32)))))));
						v439 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32)))));
						v442 = eor_r(v438, orr_r(v439, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32)))))));
						v443 = and_r(v403, v404);
						v445 = eor_r(v443, and_r(v403, v405));
						v447 = eor_r(v445, and_r(v404, v405));
						v448 = add_r(v406, v431);
						v450 = add_r(add_r(v431, v442), v447);
						if v251 {
							v477 = v402.wrapping_add(1u32);
							if v251 {
								if ((v477 < 64u32)) {
									(v398, v399, v400, v401, v402, v403, v404, v405, v406) = (v448, v398, v399, v400, v477, v450, v403, v404, v405);
									continue 'l31;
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
					v452 = lda_u32(v373, v11);
					sta_u32(v373, v11, add_r(v452, v450));
					v455 = lda_u32(v375, v11);
					sta_u32(v375, v11, add_r(v455, v403));
					v458 = lda_u32(v377, v11);
					sta_u32(v377, v11, add_r(v458, v404));
					v461 = lda_u32(v379, v11);
					sta_u32(v379, v11, add_r(v461, v405));
					v464 = lda_u32(v381, v11);
					sta_u32(v381, v11, add_r(v464, v448));
					v467 = lda_u32(v383, v11);
					sta_u32(v383, v11, add_r(v467, v398));
					v470 = lda_u32(v385, v11);
					sta_u32(v385, v11, add_r(v470, v399));
					v473 = lda_u32(v387, v11);
					sta_u32(v387, v11, add_r(v473, v400));
					return ;
				}
			}
		}
	} else {
		i87959fd11794ccd5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v106, v110, a2, a3, a4);
		return ;
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie38fd69864ddb078(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v20: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v42: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: u8;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v70: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v72: R<1>;
	let mut v65: R<1>;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v13 = ceq_r(a2, splat(0u32 as u32));
		v14 = and_r(v2, v13);
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v22, v23, v24, v25) = (v15, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v26 = any(&v22);
					if v26 {
						'b10: {
							if ((a1 < 8u32)) {
								v40 = bsl_r(v22, splat(a1 as u32), v24);
								v44 = v40;
								break 'b10;
							} else {
								v42 = bsl_r(v22, splat(8u32 as u32), v24);
								v44 = v42;
								break 'b10;
							}
						}
						v46 = clt_r(v23, v44);
						v47 = and_r(v22, v46);
						v48 = any(&v47);
						if v48 {
							v50 = v25;
							v51 = bic_r(v47, v50);
							v52 = add_r(splat(48u32 as u32), v23);
							v55 = ld_u8(base_on(&v51, 0u64.wrapping_add((a0 as u64))), ix_on(v51, v52), 1);
							v59 = bsl_r(v47, orr_r(v25, ceq_r(v55, a2)), v25);
							v60 = bic_r(v47, v14);
							v61 = any(&v60);
							if v61 {
								v65 = bsl_r(v60, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25) = (v60, v65, v44, v59);
								continue 'l3;
							} else {
								v28 = v59;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				'b15: {
					v30 = ceq_r(v28, R([vdupq_n_u32(0); 1]));
					v31 = bic_r(v15, v30);
					v33 = (((base_on(&v31, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v33 as u32)) == 0u32)) {
						v70 = 1u32;
						break 'b15;
					} else {
						v70 = 0u32;
						break 'b15;
					}
				}
				v72 = bsl_r(v15, bsl_r(v31, splat(v70 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v20 = v72;
				break 'b4;
			}
		} else {
			v20 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v20;
}

/// `consolidate_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3954b31804a4981(cx: Cx) {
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
	i3fd3a591b3692662(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie404697900e96d68(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i88f67d8d4b216084(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5d6cf7f726cab475(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_cout`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie41c9cd9809bdabb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i494b1c462fa24181(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3, a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v25), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v33 = and_r(v32, splat(7));
			v37 = v33;
			break 'b3;
		} else {
			v35 = i45bab30f158c3141(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `member_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie47f223d9ba9d5f9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v130: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v132: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v33);
					v46 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = id361c4f06d74fd9e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = if0a3fd1da431a65b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v60, v64, a2);
						v67 = bsl_r(v60, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla(cx.fp as u64 + 8448, 352);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla(cx.fp as u64 + 19712, 352);
						v85 = (l64(a0)[first(&v75)] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75)] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							i63b471503214e231(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, a0, v80, v81, a2, v83);
							v98 = fla(cx.fp as u64 + 50688, 352);
							cpy(at((cx.fp as u64 + 19712), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v75, 352);
							break 'b16;
						} else {
							i70b422a15a59a495(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, v85, v80, v89, a2, v83);
							v102 = fla(cx.fp as u64 + 50688, 352);
							cpy(at((cx.fp as u64 + 19712), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v75, 352);
							break 'b16;
						}
					}
					cpy(at((cx.fp as u64 + 8448), iota(0), 352), at((cx.fp as u64 + 19712), iota(0), 352), &v75, 352);
					v106 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(v128, v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v145, add64(v78, splat64(184u64 as u64)), v109, v128);
													v151 = lda_u64(a1, v145);
													v152 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v145, v151, a2, v128);
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v160 = bsl_r(v155, add_r(v128, splat(1u32 as u32)), v128);
														(v127, v128, v129) = (v155, v160, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v163 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v138, v78);
											v164 = bsl_r(v138, v163, v109);
											(v108, v109, v110, v111) = (v138, v164, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = ia2084da8e7e92ccc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie49a829aefd06bca(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v6 = a0.wrapping_add(8u64);
	v7 = (((v6 as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(32u64);
	v9 = (((v6 as u64)) as *const u64).read_unaligned();
	v10 = i819ffa9149343484(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, a1);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4ff4c52364e73f1(cx: Cx) {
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
	i7ec9c98c90dba4f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie51165cf05ca6885(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	'b5: {
		v10 = k;
		v26 = (l64(a0)[first(&v10)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v10, v28);
		v30 = (l64(a3)[first(&v10)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v10, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = a2.wrapping_add(20u64);
				v38 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v38.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v48 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v49 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v48 as u32));
					v51 = lda_u32(add64(v49, splat64(320u64 as u64)), v10);
					v52 = add_r(splat(320u32 as u32), v51);
					v54 = lda_u32(add64(v49, splat64(616u64 as u64)), v10);
					v56 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v52, v54).0[r], vdupq_n_s32(-2))));
					v59 = v56;
					break 'b6;
				} else {
					v59 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v61 = cgt_r(v59, splat(0u32 as u32));
				v62 = and_r(v10, v61);
				v63 = bsl_r(v62, v59, splat(0u32 as u32));
				v64 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v64.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v70 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v71 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v70 as u32));
					v73 = lda_u32(add64(v71, splat64(320u64 as u64)), v10);
					v74 = add_r(splat(320u32 as u32), v73);
					v76 = lda_u32(add64(v71, splat64(616u64 as u64)), v10);
					v78 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v74, v76).0[r], vdupq_n_s32(-2))));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v83 = cgt_r(v81, v63);
				v84 = and_r(v10, v83);
				v85 = bsl_r(v84, v81, v63);
				v86 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v86.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v92 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v93 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v92 as u32));
					v95 = lda_u32(add64(v93, splat64(320u64 as u64)), v10);
					v96 = add_r(splat(320u32 as u32), v95);
					v98 = lda_u32(add64(v93, splat64(616u64 as u64)), v10);
					v100 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v96, v98).0[r], vdupq_n_s32(-2))));
					v103 = v100;
					break 'b12;
				} else {
					v103 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v105 = cgt_r(v103, v85);
				v106 = and_r(v10, v105);
				v107 = bsl_r(v106, v103, v85);
				v108 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v108.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v114 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v115 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v114 as u32));
					v117 = lda_u32(add64(v115, splat64(320u64 as u64)), v10);
					v118 = add_r(splat(320u32 as u32), v117);
					v120 = lda_u32(add64(v115, splat64(616u64 as u64)), v10);
					v122 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v118, v120).0[r], vdupq_n_s32(-2))));
					v125 = v122;
					break 'b15;
				} else {
					v125 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v127 = cgt_r(v125, v107);
				v128 = and_r(v10, v127);
				v129 = bsl_r(v128, v125, v107);
				v130 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v130.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v136 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v137 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v136 as u32));
					v139 = lda_u32(add64(v137, splat64(320u64 as u64)), v10);
					v140 = add_r(splat(320u32 as u32), v139);
					v142 = lda_u32(add64(v137, splat64(616u64 as u64)), v10);
					v144 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v140, v142).0[r], vdupq_n_s32(-2))));
					v147 = v144;
					break 'b18;
				} else {
					v147 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v149 = cgt_r(v147, v129);
				v150 = and_r(v10, v149);
				v151 = bsl_r(v150, v147, v129);
				v152 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v152.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v158 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v159 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v158 as u32));
					v161 = lda_u32(add64(v159, splat64(320u64 as u64)), v10);
					v162 = add_r(splat(320u32 as u32), v161);
					v164 = lda_u32(add64(v159, splat64(616u64 as u64)), v10);
					v166 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v162, v164).0[r], vdupq_n_s32(-2))));
					v169 = v166;
					break 'b21;
				} else {
					v169 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v171 = cgt_r(v169, v151);
				v172 = and_r(v10, v171);
				v173 = bsl_r(v172, v169, v151);
				v174 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v174.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v180 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v181 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v180 as u32));
					v183 = lda_u32(add64(v181, splat64(320u64 as u64)), v10);
					v184 = add_r(splat(320u32 as u32), v183);
					v186 = lda_u32(add64(v181, splat64(616u64 as u64)), v10);
					v188 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v184, v186).0[r], vdupq_n_s32(-2))));
					v191 = v188;
					break 'b24;
				} else {
					v191 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v193 = cgt_r(v191, v173);
				v194 = and_r(v10, v193);
				v195 = bsl_r(v194, v191, v173);
				v196 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v196.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v202 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v203 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v202 as u32));
					v205 = lda_u32(add64(v203, splat64(320u64 as u64)), v10);
					v206 = add_r(splat(320u32 as u32), v205);
					v208 = lda_u32(add64(v203, splat64(616u64 as u64)), v10);
					v210 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v206, v208).0[r], vdupq_n_s32(-2))));
					v213 = v210;
					break 'b27;
				} else {
					v213 = splat(0u32 as u32);
					break 'b27;
				}
			}
			v215 = cgt_r(v213, v195);
			v216 = and_r(v10, v215);
			v217 = bsl_r(v216, v213, v195);
			v45 = v217;
			break 'b5;
		} else {
			v43 = ib50105b7c0541076(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = splat(v43 as u32);
			break 'b5;
		}
	}
	return v45;
}

