//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn ie36c7355d874ba1f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: bool;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v126: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<4>;
	let mut v138: R<4>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v183: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v194: R<4>;
	let mut v197: R<4>;
	let mut v169: bool;
	let mut v201: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v212: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v225: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v251: R<4>;
	let mut v213: R<4>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v273: R<4>;
	let mut v252: bool;
	let mut v264: R<4>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v367: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v289: R<4>;
	let mut v293: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v318: R<4>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v330: R<4>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v339: R<4>;
	let mut v343: R<4>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v355: R<4>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v378: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v394: R<4>;
	let mut v398: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v408: R<4>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<4>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v443: R<4>;
	let mut v446: R<4>;
	let mut v368: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v447: bool;
	let mut v452: R<2>;
	let mut v453: R<4>;
	let mut v457: R<4>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v493: R<4>;
	let mut v497: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v507: R<4>;
	let mut v509: R<4>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v518: R<4>;
	let mut v522: R<4>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v537: R<4>;
	let mut v542: R<4>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<4>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v557: R<4>;
	let mut v561: R<4>;
	let mut v564: R<4>;
	let mut v565: R<4>;
	let mut v571: R<4>;
	let mut v574: R<4>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = 0u64;
		v35 = (l64(a0)[first(&v8)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v8, v37);
		v39 = any(&v38);
		if v39 {
			v41 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v44 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v8);
			v48 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v49 = cat_w(v48, R([vdupq_n_u32(0); 2]));
			v53 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v57 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v48, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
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
					v80 = lda_u32(add64(a0, cat_w(v77, R([vdupq_n_u32(0); 2]))), v69);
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
						v99 = lo::<2, 4>(shr64(v97, (6u64 as u32) % 64));
						v101 = and_r((lo::<2, 4>(v97)), splat(63u32 as u32));
						v103 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v106 = lda_u64(add64(a0, cat_w(v103, R([vdupq_n_u32(0); 2]))), v92);
						v110 = lda_u64(add64(a0, cat_w(add_r(v103, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
						v113 = shrv64(v106, and_r(lo::<2, 4>(cat_w(and_r(v101, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v114 = shl64(v110, (1u64 as u32) % 64);
						v122 = bsl_w(v92, add64(v53, and_r(orr_r(v113, shlv64(v114, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v101), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63)), splat64(0u64 as u64));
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
									v143 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v132);
									v147 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v132);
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
										v172 = lo::<2, 4>(shr64(v161, (6u64 as u32) % 64));
										v174 = and_r((lo::<2, 4>(v161)), splat(63u32 as u32));
										v176 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v179 = lda_u64(add64(a0, cat_w(v176, R([vdupq_n_u32(0); 2]))), v164);
										v183 = lda_u64(add64(a0, cat_w(add_r(v176, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v164);
										v186 = shrv64(v179, and_r(lo::<2, 4>(cat_w(and_r(v174, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v187 = shl64(v183, (1u64 as u32) % 64);
										v194 = bsl_w(v164, and_r(orr_r(v186, shlv64(v187, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v174), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63), splat64(0u64 as u64));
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
											v218 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v207);
											v220 = bsl_w(v207, cat_w(v218, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
											v225 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v220)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v229 = cne_r(and_r(ge64(v220, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v230 = bic_r(v207, v229);
											v232 = bsl_w(v207, bsl_w(v230, v225, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v236 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v207);
											v237 = cat_w(v236, R([vdupq_n_u32(0); 2]));
											v238 = add_r(a1, splat(56u32 as u32));
											v241 = lda_u32(add64(a0, cat_w(v238, R([vdupq_n_u32(0); 2]))), v207);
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
															v281 = lo::<2, 4>(shr64(v279, (6u64 as u32) % 64));
															v283 = and_r((lo::<2, 4>(v279)), splat(63u32 as u32));
															v285 = bsl_r(v269, R(core::array::from_fn(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v258);
															v286 = add_r(v247, v285);
															v289 = lda_u64(add64(a0, cat_w(v286, R([vdupq_n_u32(0); 2]))), v269);
															v293 = lda_u64(add64(a0, cat_w(add_r(v286, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v269);
															v296 = shrv64(v289, and_r(lo::<2, 4>(cat_w(and_r(v283, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
															v297 = shl64(v293, (1u64 as u32) % 64);
															v307 = cne_r(and_r(ge64(v41, and_r(orr_r(v296, shlv64(v297, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v283), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v232)), splat(1)), splat((0i64 as i32) as u32));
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
											v332 = lo::<2, 4>(shr64(v330, (6u64 as u32) % 64));
											v334 = and_r((lo::<2, 4>(v330)), splat(63u32 as u32));
											v336 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v332.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v339 = lda_u64(add64(a0, cat_w(v336, R([vdupq_n_u32(0); 2]))), v207);
											v343 = lda_u64(add64(a0, cat_w(add_r(v336, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v207);
											v346 = shrv64(v339, and_r(lo::<2, 4>(cat_w(and_r(v334, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v347 = shl64(v343, (1u64 as u32) % 64);
											v355 = bsl_w(v207, add64(v53, and_r(orr_r(v346, shlv64(v347, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v334), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63)), splat64(0u64 as u64));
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
												v373 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v362);
												v374 = cat_w(v373, R([vdupq_n_u32(0); 2]));
												v378 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v373, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v382 = cne_r(and_r(ge64(v374, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v383 = bic_r(v362, v382);
												v384 = bsl_w(v383, v378, splat64(18446744073709551615u64 as u64));
												v385 = mul64(v41, v374);
												v387 = lo::<2, 4>(shr64(v385, (6u64 as u32) % 64));
												v389 = and_r((lo::<2, 4>(v385)), splat(63u32 as u32));
												v391 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v387.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v394 = lda_u64(add64(a0, cat_w(v391, R([vdupq_n_u32(0); 2]))), v362);
												v398 = lda_u64(add64(a0, cat_w(add_r(v391, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v362);
												v401 = shrv64(v394, and_r(lo::<2, 4>(cat_w(and_r(v389, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v402 = shl64(v398, (1u64 as u32) % 64);
												v408 = and_r(orr_r(v401, shlv64(v402, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v389), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v384);
												v409 = add_r(a1, splat(56u32 as u32));
												v412 = lda_u32(add64(a0, cat_w(v409, R([vdupq_n_u32(0); 2]))), v362);
												v414 = v412;
												v415 = and_r(v409, splat(v83 as u32));
												v417 = add_r(v415, mul_r(v414, splat(8u32 as u32)));
												v418 = mul64(v408, v49);
												v420 = lo::<2, 4>(shr64(v418, (6u64 as u32) % 64));
												v422 = and_r((lo::<2, 4>(v418)), splat(63u32 as u32));
												v424 = add_r(v417, R(core::array::from_fn(|r| vshlq_u32(v420.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v427 = lda_u64(add64(a0, cat_w(v424, R([vdupq_n_u32(0); 2]))), v362);
												v431 = lda_u64(add64(a0, cat_w(add_r(v424, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v362);
												v434 = shrv64(v427, and_r(lo::<2, 4>(cat_w(and_r(v422, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v435 = shl64(v431, (1u64 as u32) % 64);
												v443 = bsl_w(v362, add64(v53, and_r(orr_r(v434, shlv64(v435, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v422), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63)), splat64(0u64 as u64));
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
												v452 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v453 = cat_w(v452, R([vdupq_n_u32(0); 2]));
												v457 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v452, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v461 = cne_r(and_r(ge64(v453, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v462 = bic_r(v363, v461);
												v463 = bsl_w(v462, v457, splat64(18446744073709551615u64 as u64));
												v467 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v468 = cat_w(v467, R([vdupq_n_u32(0); 2]));
												v469 = add_r(a1, splat(56u32 as u32));
												v472 = lda_u32(add64(a0, cat_w(v469, R([vdupq_n_u32(0); 2]))), v363);
												v474 = v472;
												v475 = and_r(v469, splat(v83 as u32));
												v477 = add_r(v475, mul_r(v474, splat(8u32 as u32)));
												v482 = shl64(add64(shr64(add64(mul64(v468, v49), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v483 = shr64(v41, (7u64 as u32) % 64);
												v484 = mul64(v483, v49);
												v486 = lo::<2, 4>(shr64(v484, (6u64 as u32) % 64));
												v488 = and_r((lo::<2, 4>(v484)), splat(63u32 as u32));
												v490 = add_r(v477, R(core::array::from_fn(|r| vshlq_u32(v486.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v493 = lda_u64(add64(a0, cat_w(v490, R([vdupq_n_u32(0); 2]))), v363);
												v497 = lda_u64(add64(a0, cat_w(add_r(v490, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v500 = shrv64(v493, and_r(lo::<2, 4>(cat_w(and_r(v488, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v501 = shl64(v497, (1u64 as u32) % 64);
												v507 = and_r(orr_r(v500, shlv64(v501, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v488), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63);
												v509 = add64(v482, mul64(v483, v453));
												v511 = lo::<2, 4>(shr64(v509, (6u64 as u32) % 64));
												v513 = and_r((lo::<2, 4>(v509)), splat(63u32 as u32));
												v515 = add_r(v477, R(core::array::from_fn(|r| vshlq_u32(v511.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v518 = lda_u64(add64(a0, cat_w(v515, R([vdupq_n_u32(0); 2]))), v363);
												v522 = lda_u64(add64(a0, cat_w(add_r(v515, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v525 = shrv64(v518, and_r(lo::<2, 4>(cat_w(and_r(v513, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v526 = shl64(v522, (1u64 as u32) % 64);
												v532 = and_r(orr_r(v525, shlv64(v526, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v513), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v463);
												v533 = and_r(v532, splat64(127u64 as u64));
												v534 = shr64(v532, (7u64 as u32) % 64);
												v537 = add64(v534, mul64(and_r(v41, splat64(127u64 as u64)), v533));
												v542 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v533)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v546 = cne_r(and_r(ge64(v533, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v547 = bic_r(v363, v546);
												v548 = bsl_w(v547, v542, splat64(18446744073709551615u64 as u64));
												v550 = lo::<2, 4>(shr64(v537, (6u64 as u32) % 64));
												v552 = and_r((lo::<2, 4>(v537)), splat(63u32 as u32));
												v554 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v550.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v557 = lda_u64(add64(a0, cat_w(v554, R([vdupq_n_u32(0); 2]))), v363);
												v561 = lda_u64(add64(a0, cat_w(add_r(v554, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v564 = shrv64(v557, and_r(lo::<2, 4>(cat_w(and_r(v552, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v565 = shl64(v561, (1u64 as u32) % 64);
												v571 = and_r(orr_r(v564, shlv64(v565, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v552), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v548);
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
			v73 = i89f6d1db711224bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v35, a1, a2);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `bloom_word_at`, called.
pub(super) unsafe fn ie38042e4df409e50(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = ie7a688e623432f08(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
}

/// `po_drawn`, called.
pub(super) unsafe fn ie3a99a40cc19eb4f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) {
	let mut v4: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	ibfa429f3e0cb4575(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 2])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<2, 4>(bsl_w(v4, { let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 2])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words2(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words2(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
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

/// `wave_head_clear_inner`, called.
pub(super) unsafe fn ie3ff9edb75f6713e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<2>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<2>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<2>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 37376);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words2(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_write_inner`, called.
pub(super) unsafe fn ie42873245fbbf642(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v56: i64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v236: R<4>;
	let mut v278: u32;
	let mut v280: R<4>;
	let mut v285: R<4>;
	let mut v286: i32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v296: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v267: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v310: R<4>;
	let mut v311: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v314: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v275: R<2>;
	let mut v326: R<4>;
	let mut v330: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v346: u32;
	let mut v347: u64;
	let mut v349: u32;
	v8 = k;
	v56 = 0i64;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 48640);
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v8, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v8, v110);
		v112 = bic_r(v8, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v112, v65, v128);
			v131 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v133 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v134 = ie97f9722926eef59(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v112, splat64(v126 as u64), splat64(v129 as u64), v93, v131, v133);
			v135 = mul_r(splat(8u32 as u32), v93);
			v138 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(3u32 as u32))));
			v141 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v112, v138), 1);
			v142 = ceq_r(v134, splat(4294967295u32 as u32));
			v145 = orr_r(v142, ceq_r(v141, splat(268435455u32 as u32)));
			v146 = and_r(v112, v145);
			v147 = orr_r(v111, v146);
			v148 = bic_r(v112, v147);
			v149 = any(&v148);
			if v149 {
				v154 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(5u32 as u32))));
				v156 = add64(splat64(v129 as u64), cat_w(v154, R([vdupq_n_u32(0); 2])));
				v157 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v154), 1);
				v160 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(0u32 as u32))));
				v163 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v160), 1);
				v164 = mul_r(splat(8u32 as u32), v163);
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(2u32 as u32))));
				v170 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v167), 1);
				v173 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(1u32 as u32))));
				v176 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v173), 1);
				v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(1u32 as u32))));
				v182 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v179), 1);
				v183 = cne_r(v157, splat(6u32 as u32));
				v184 = ceq_r(v157, splat(6u32 as u32));
				v185 = ceq_r(v157, splat(7u32 as u32));
				v186 = orr_r(v184, v185);
				v187 = v185;
				v188 = and_r(v148, v187);
				v189 = bic_r(v148, v187);
				v192 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(6u32 as u32))));
				v195 = ld_u32(base_on(&v188, 0u64.wrapping_add((v129 as u64))), ix_on(v188, v192), 1);
				v196 = bsl_r(v189, v141, v195);
				v198 = ceq_r(v196, splat(268435455u32 as u32));
				v199 = and_r(v148, v198);
				v200 = orr_r(v147, v199);
				v201 = bic_r(v148, v200);
				v202 = any(&v201);
				if v202 {
					v205 = add_r(splat(2u32 as u32), v134);
					v209 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v201, v205), 4);
					v210 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v201, v65, v209);
					(v213, v214, v215) = (v201, splat(0u32 as u32), splat64(v56 as u64));
					'l15: loop {
						'b20: {
							v216 = any(&v213);
							if v216 {
								v223 = clt_r(v214, v182);
								v224 = and_r(v213, v223);
								v225 = any(&v224);
								if v225 {
									'b25: {
										v228 = icdab8386a358393f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v224, v65, v170, v176, v214);
										v229 = add_r(v214, splat(1u32 as u32));
										v231 = clt_r(v229, v182);
										v232 = and_r(v224, v231);
										v233 = any(&v232);
										if v233 {
											v236 = fla(cx.fp as u64 + 23808, 128);
											sta_u64(add64(v236, mul64(cat_w(v214, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v232, v228);
											break 'b25;
										} else {
											break 'b25;
										}
									}
									'b31: {
										v243 = v183;
										v244 = and_r(v224, v243);
										v245 = any(&v244);
										if v245 {
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v210, v141, v214, v228);
											break 'b31;
										} else {
											break 'b31;
										}
									}
									'b37: {
										v250 = v186;
										v251 = and_r(v224, v250);
										v252 = any(&v251);
										if v252 {
											v255 = ceq_r(v229, v182);
											v256 = and_r(v251, v255);
											v257 = bic_r(v251, v255);
											v260 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(2u32 as u32))));
											v263 = ld_u32(base_on(&v256, 0u64.wrapping_add((v129 as u64))), ix_on(v256, v260), 1);
											v267 = bsl_w(v257, v228, bsl_w(v256, cat_w(sub_r(splat(4294967295u32 as u32), v263), R([vdupq_n_u32(0); 2])), v215));
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v251, v210, v196, v214, v267);
											v271 = v267;
											break 'b37;
										} else {
											v271 = v215;
											break 'b37;
										}
									}
									v272 = bic_r(v224, v200);
									v273 = any(&v272);
									if v273 {
										v275 = bsl_r(v272, v229, v214);
										(v213, v214, v215) = (v272, v275, v271);
										continue 'l15;
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						'b26: {
							v218 = v183;
							v219 = and_r(v201, v218);
							v220 = any(&v219);
							if v220 {
								v278 = ((-1i64 as i32) as u32);
								v280 = lda_u64(add64(v210, splat64(600u64 as u64)), v219);
								v285 = add64(v210, add64(v280, cat_w(mul_r(splat(4u32 as u32), v141), R([vdupq_n_u32(0); 2]))));
								v286 = (v278 as i32);
								sta_u32(v285, v219, splat(v286 as u32));
								ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v219, v210, v141, splat(v286 as u32));
								break 'b26;
							} else {
								break 'b26;
							}
						}
						'b32: {
							v291 = v186;
							v292 = and_r(v201, v291);
							v293 = any(&v292);
							if v293 {
								v296 = lda_u64(add64(v210, splat64(600u64 as u64)), v292);
								sta_u32(add64(v210, add64(v296, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 2])))), v292, splat((1i64 as i32) as u32));
								ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v292, v210, v196, splat((1i64 as i32) as u32));
								break 'b32;
							} else {
								break 'b32;
							}
						}
						if ((v133 != 4u32)) {
							return ;
						} else {
							if v202 {
								'b44: {
									v310 = fla(cx.fp as u64 + 27904, 48);
									v311 = v79.wrapping_add(40u64);
									v312 = (((v311 as u64)) as *const u32).read_unaligned();
									v313 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v201, v65, v312);
									v314 = fla(cx.fp as u64 + 29440, 48);
									v316 = splat(if ((v129 == v129)) { u32::MAX } else { 0 });
									v317 = bic_r(v201, v316);
									v319 = splat(if ((v313 == v313)) { u32::MAX } else { 0 });
									v320 = bic_r(v201, v319);
									v321 = orr_r(v317, v320);
									v322 = any(&v321);
									if v322 {
										i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v201, v79, splat64(v129 as u64), splat64(v313 as u64), 2u32, v131, v133);
										v326 = fla(cx.fp as u64 + 34816, 48);
										cpy(at((cx.fp as u64 + 29440), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v201, 48);
										break 'b44;
									} else {
										i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v201, v79, v129, v313, 2u32, v131, v133);
										v330 = (cx.fp as u64 + 34816);
										cpy(at((cx.fp as u64 + 29440), iota(0), 48), [(v330 as u64); 8], &v201, 48);
										break 'b44;
									}
								}
								cpy(at((cx.fp as u64 + 27904), iota(0), 48), at((cx.fp as u64 + 29440), iota(0), 48), &v201, 48);
								v334 = (((v311 as u64)) as *const u32).read_unaligned();
								v335 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v201, v65, v334);
								v336 = fla(cx.fp as u64 + 23808, 128);
								v337 = sub_r(v182, splat(1u32 as u32));
								v338 = R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
								i818294a6de9c1644(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v201, splat64(v65 as u64), splat64(v126 as u64), v310, splat64(v335 as u64), v134, v336, v337, splat(if true { u32::MAX } else { 0 }), orr_r(v338, add_r(v196, splat(1u32 as u32))));
								v342 = bic_r(v201, v291);
								{ let i = words2(v154); stj_u32(v201, bsl_r(v342, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v293 {
									v346 = (((v311 as u64)) as *const u32).read_unaligned();
									v347 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v292, v65, v346);
									v349 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									ic1110106bbbefd4f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v292, splat64(v347 as u64), splat(v349 as u32), v134, v210, v196);
									return ;
								} else {
									return ;
								}
							} else {
								return ;
							}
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
}

/// `wave_retract_scan_items_inner`, called.
pub(super) unsafe fn ie43555fb77a97f7e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i68a9c73553a85afb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `phase_seal`, called.
pub(super) unsafe fn ie4516826485e72a9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<2>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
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
	let mut v72: R<2>;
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
	let mut v108: R<2>;
	let mut v111: R<2>;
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
				i81b40c7811845cb2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, a2);
				v38 = fla(cx.fp as u64 + 36352, 248);
				cpy(at((cx.fp as u64 + 10240), iota(0), 248), at((cx.fp as u64 + 36352), iota(0), 248), &v15, 248);
				v40 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v40)[last(&v15)] as u32));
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
					v76 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29);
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
			(((v98 as u64)) as *mut u64).write_unaligned((l64(cat_w(v72, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = (words2(add_r(v72, splat(v73 as u32)))[first(&v15)] as u32);
				v108 = i97bbb4a8f6e76964(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29, v107);
				v111 = v108;
				break 'b11;
			} else {
				v111 = splat(0u32 as u32);
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned((l64(cat_w(v111, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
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

/// `consolidate_place_items_inner`, called.
pub(super) unsafe fn ie46091f803807306(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i478660aa86a379a1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `scan_item`, called.
pub(super) unsafe fn ie4ba27a76c11f64a(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<4>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v186: R<4>;
	let mut v190: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v207: R<4>;
	let mut v211: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words2(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla(cx.fp as u64 + 2304, 24);
			v37 = (l64(v35)[first(&v30)] as u64);
			i30b7d711c1d566ff(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla(cx.fp as u64 + 11264, 24);
			cpy(at((cx.fp as u64 + 2304), iota(0), 24), at((cx.fp as u64 + 11264), iota(0), 24), &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v42 = fla(cx.fp as u64 + 7680, 32);
			cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v30, 32);
			v46 = v30;
			break 'b3;
		} else {
			v46 = v11;
			break 'b3;
		}
	}
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		'b8: {
			v51 = bsl_r(v47, sub_r(a4, a3), a4);
			v53 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v55 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v57 = ceq_r(v51, splat(0u32 as u32));
			v58 = and_r(v47, v57);
			v59 = any(&v58);
			if v59 {
				v62 = fla(cx.fp as u64 + 1280, 32);
				v63 = 328u32.wrapping_add(v53);
				v64 = fla(cx.fp as u64 + 9472, 24);
				zro(at((cx.fp as u64 + 9472), iota(0), 24), &v58, 24);
				{ let i = words2(iota(0)); stj_u64(v58, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v67 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words2(iota(0)); stj_u32(v58, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v69 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words2(iota(0)); stj_u32(v58, splat(v63 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v71 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words2(iota(0)); stj_u8(v58, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v73 = fla(cx.fp as u64 + 10240, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v58, 24);
				v75 = fla(cx.fp as u64 + 2816, 24);
				cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v58, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v58, 24);
				{ let i = words2(iota(0)); stj_u32(v58, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v79 = fla(cx.fp as u64 + 7680, 32);
				cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v58, 32);
				v81 = orr_r(v46, v58);
				v84 = v81;
				break 'b8;
			} else {
				v84 = v46;
				break 'b8;
			}
		}
		v85 = bic_r(v47, v84);
		v86 = any(&v85);
		if v86 {
			'b13: {
				v89 = ceq_r(v51, splat(1u32 as u32));
				v90 = and_r(v85, v89);
				v91 = any(&v90);
				if v91 {
					v94 = fla(cx.fp as u64 + 1280, 32);
					v95 = 328u32.wrapping_add(v53);
					v96 = v95.wrapping_add(v55);
					v97 = fla(cx.fp as u64 + 9472, 24);
					zro(at((cx.fp as u64 + 9472), iota(0), 24), &v90, 24);
					{ let i = words2(iota(0)); stj_u64(v90, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v100 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words2(iota(0)); stj_u32(v90, splat(v95 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v102 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words2(iota(0)); stj_u32(v90, splat(v96 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v104 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words2(iota(0)); stj_u8(v90, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v106 = fla(cx.fp as u64 + 10240, 24);
					cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v90, 24);
					v108 = fla(cx.fp as u64 + 2816, 24);
					cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v90, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v90, 24);
					{ let i = words2(iota(0)); stj_u32(v90, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v112 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v90, 32);
					v114 = orr_r(v84, v90);
					v117 = v114;
					break 'b13;
				} else {
					v117 = v84;
					break 'b13;
				}
			}
			v118 = bic_r(v85, v117);
			v119 = any(&v118);
			if v119 {
				'b18: {
					v121 = sub_r(v51, splat(2u32 as u32));
					v122 = R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-1))));
					v124 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v122));
					v125 = and_r(v121, splat(1));
					v127 = add_r(v124, mul_r(splat(4u32 as u32), v125));
					v130 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v118, v127), 1);
					v131 = ceq_r(v125, splat(1u32 as u32));
					v132 = v131;
					v133 = bic_r(v118, v132);
					{ let i = words2(iota(0)); stj_u32(v118, add_r(v124, bsl_r(v133, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v137 = ceq_r(v130, splat(4294967295u32 as u32));
					v138 = and_r(v137, splat(1));
					{ let i = words2(iota(0)); stj_u8(v118, and_r(cne_r(bsl_r(v133, and_r(orr_r(v137, ceq_r(v130, splat(4294967294u32 as u32))), splat(1)), v138), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v145 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
					v147 = ceq_r(v145, R([vdupq_n_u32(0); 2]));
					v148 = and_r(v118, v147);
					v149 = any(&v148);
					if v149 {
						v152 = fla(cx.fp as u64 + 1280, 32);
						v153 = fla(cx.fp as u64 + 9472, 24);
						zro(at((cx.fp as u64 + 9472), iota(0), 24), &v148, 24);
						{ let i = words2(iota(0)); stj_u64(v148, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v156 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words2(iota(0)); stj_u32(v148, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v158 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words2(iota(0)); stj_u32(v148, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v160 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words2(iota(0)); stj_u8(v148, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v162 = fla(cx.fp as u64 + 10240, 24);
						cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v148, 24);
						v164 = fla(cx.fp as u64 + 3840, 24);
						cpy(at((cx.fp as u64 + 3840), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v148, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v148, 24);
						v167 = fla(cx.fp as u64 + 7680, 32);
						cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v148, 32);
						v169 = orr_r(v117, v148);
						v172 = v169;
						break 'b18;
					} else {
						v172 = v117;
						break 'b18;
					}
				}
				v173 = bic_r(v118, v172);
				v174 = any(&v173);
				if v174 {
					'b23: {
						v176 = fla(cx.fp as u64 + 3840, 56);
						v177 = fla(cx.fp as u64 + 5632, 56);
						v178 = (l64(a0)[first(&v173)] as u64);
						v180 = eq64(a0, splat64(v178 as u64));
						v181 = bic_r(v173, v180);
						v182 = any(&v181);
						if v182 {
							iebe326e47eed4332(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v173, a0, v122);
							v186 = fla(cx.fp as u64 + 12288, 56);
							cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v173, 56);
							break 'b23;
						} else {
							i0badb52197f4731e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v173, v178, v122);
							v190 = fla(cx.fp as u64 + 12288, 56);
							cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v173, 56);
							break 'b23;
						}
					}
					cpy(at((cx.fp as u64 + 3840), iota(0), 56), at((cx.fp as u64 + 5632), iota(0), 56), &v173, 56);
					v194 = and_r(v173, v132);
					v195 = bic_r(v173, v132);
					v196 = fla(cx.fp as u64 + 3890, 56);
					v197 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v198 = and_r(v197, splat(1));
					v199 = fla(cx.fp as u64 + 3888, 56);
					v200 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u8(v173, and_r(cne_r(bsl_r(v195, and_r(v200, splat(1)), v198), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u8(v173, and_r(orr_r(v131, v137), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v207 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v195, v176, add64(v176, splat64(24u64 as u64)))), &v173, 24);
					v211 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v173, 32);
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
		return ;
	}
}

/// `wv_own_set_chain`, called.
pub(super) unsafe fn ie4cfad0f014ab1c8(cx: Cx, k: R<2>, a0: u64) -> bool {
	let mut v3: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = i19a9770fe090169d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = ib160fce2ee2013d5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `sk_clear_form`, called.
pub(super) unsafe fn ie4d226916d1d958e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: u32) {
	let mut v1: R<2>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v44: u64;
	let mut v59: bool;
	let mut v52: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: R<2>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words2(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v52 = bsl_r(v40, add_r(v35, splat(a5 as u32)), v35);
							(v34, v35) = (v40, v52);
							continue 'l6;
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
	}
	if ((v27 == 3u32)) {
		(v57, v58) = (v1, a4);
		'l14: loop {
			v59 = any(&v57);
			if v59 {
				v62 = clt_r(v58, splat(8192u32 as u32));
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v67 = a0.wrapping_add(51536u64);
					{ let i = words2(v58); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((v67 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v64 {
						v75 = bsl_r(v63, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58) = (v63, v75);
						continue 'l14;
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

/// `cache_commit_commit_items_inner`, called.
pub(super) unsafe fn ie4e8e0f77c963f98(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words2(v141)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_count`'s chunk of every lane.
pub(super) unsafe fn ie503ce0076851804(cx: Cx) {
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
	i061b73e012fe19bd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_clear_items_inner`, called.
pub(super) unsafe fn ie56003f8c215b928(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ie648a3f02155970e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, splat(v150 as u32), v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

