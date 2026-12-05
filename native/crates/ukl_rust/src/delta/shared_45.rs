//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn i905467efb8796150(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v124: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v141: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v136: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v167: bool;
	let mut v199: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<4>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v223: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v249: R<4>;
	let mut v211: R<4>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v268: R<4>;
	let mut v250: bool;
	let mut v259: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v283: R<4>;
	let mut v287: R<4>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<4>;
	let mut v331: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v343: R<4>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v366: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v382: R<4>;
	let mut v386: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v419: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v356: R<4>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v435: bool;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v445: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v455: R<2>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v481: R<4>;
	let mut v485: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v495: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<4>;
	let mut v510: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v522: R<4>;
	let mut v525: R<4>;
	let mut v530: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v545: R<4>;
	let mut v549: R<4>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v559: R<4>;
	let mut v562: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v33 = (l64(a0)[first(&v8) & 7] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v8, v35);
		v37 = any(&v36);
		if v37 {
			v39 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v42 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v8);
			v46 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
			v51 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v55 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v46, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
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
					v78 = lda_u32(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 2]))), v67);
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
						v97 = lo::<2, 4>(shr64(v95, (6u64 as u32) % 64));
						v99 = and_r((lo::<2, 4>(v95)), splat(63u32 as u32));
						v101 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v104 = lda_u64(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v90);
						v108 = lda_u64(add64(a0, cat_w(add_r(v101, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
						v111 = shrv64(v104, and_r(lo::<2, 4>(cat_w(and_r(v99, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v112 = shl64(v108, (1u64 as u32) % 64);
						v120 = bsl_w(v90, add64(v51, and_r(orr_r(v111, shlv64(v112, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v99), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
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
									v141 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
									v145 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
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
										v170 = lo::<2, 4>(shr64(v159, (6u64 as u32) % 64));
										v172 = and_r((lo::<2, 4>(v159)), splat(63u32 as u32));
										v174 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v177 = lda_u64(add64(a0, cat_w(v174, R([vdupq_n_u32(0); 2]))), v162);
										v181 = lda_u64(add64(a0, cat_w(add_r(v174, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
										v184 = shrv64(v177, and_r(lo::<2, 4>(cat_w(and_r(v172, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v185 = shl64(v181, (1u64 as u32) % 64);
										v192 = bsl_w(v162, and_r(orr_r(v184, shlv64(v185, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v172), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61), splat64(0u64 as u64));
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
											v216 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v218 = bsl_w(v205, cat_w(v216, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
											v223 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v218)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v227 = cne_r(and_r(ge64(v218, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v228 = bic_r(v205, v227);
											v230 = bsl_w(v205, bsl_w(v228, v223, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v234 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v235 = cat_w(v234, R([vdupq_n_u32(0); 2]));
											v236 = add_r(a1, splat(56u32 as u32));
											v239 = lda_u32(add64(a0, cat_w(v236, R([vdupq_n_u32(0); 2]))), v205);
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
															v276 = lo::<2, 4>(shr64(v274, (6u64 as u32) % 64));
															v278 = and_r((lo::<2, 4>(v274)), splat(63u32 as u32));
															v280 = add_r(v245, R(core::array::from_fn(|r| vshlq_u32(v276.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
															v283 = lda_u64(add64(a0, cat_w(v280, R([vdupq_n_u32(0); 2]))), v264);
															v287 = lda_u64(add64(a0, cat_w(add_r(v280, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
															v290 = shrv64(v283, and_r(lo::<2, 4>(cat_w(and_r(v278, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
															v291 = shl64(v287, (1u64 as u32) % 64);
															v301 = cne_r(and_r(ge64(v39, and_r(orr_r(v290, shlv64(v291, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v278), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v230)), splat(1)), splat((0i64 as i32) as u32));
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
											v320 = lo::<2, 4>(shr64(v318, (6u64 as u32) % 64));
											v322 = and_r((lo::<2, 4>(v318)), splat(63u32 as u32));
											v324 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v327 = lda_u64(add64(a0, cat_w(v324, R([vdupq_n_u32(0); 2]))), v205);
											v331 = lda_u64(add64(a0, cat_w(add_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v334 = shrv64(v327, and_r(lo::<2, 4>(cat_w(and_r(v322, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v335 = shl64(v331, (1u64 as u32) % 64);
											v343 = bsl_w(v205, add64(v51, and_r(orr_r(v334, shlv64(v335, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v322), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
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
												v361 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v362 = cat_w(v361, R([vdupq_n_u32(0); 2]));
												v366 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v361, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v370 = cne_r(and_r(ge64(v362, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v371 = bic_r(v350, v370);
												v372 = bsl_w(v371, v366, splat64(18446744073709551615u64 as u64));
												v373 = mul64(v39, v362);
												v375 = lo::<2, 4>(shr64(v373, (6u64 as u32) % 64));
												v377 = and_r((lo::<2, 4>(v373)), splat(63u32 as u32));
												v379 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v375.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v382 = lda_u64(add64(a0, cat_w(v379, R([vdupq_n_u32(0); 2]))), v350);
												v386 = lda_u64(add64(a0, cat_w(add_r(v379, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v389 = shrv64(v382, and_r(lo::<2, 4>(cat_w(and_r(v377, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v390 = shl64(v386, (1u64 as u32) % 64);
												v396 = and_r(orr_r(v389, shlv64(v390, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v377), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v372);
												v397 = add_r(a1, splat(56u32 as u32));
												v400 = lda_u32(add64(a0, cat_w(v397, R([vdupq_n_u32(0); 2]))), v350);
												v402 = v400;
												v403 = and_r(v397, splat(v81 as u32));
												v405 = add_r(v403, mul_r(v402, splat(8u32 as u32)));
												v406 = mul64(v396, v47);
												v408 = lo::<2, 4>(shr64(v406, (6u64 as u32) % 64));
												v410 = and_r((lo::<2, 4>(v406)), splat(63u32 as u32));
												v412 = add_r(v405, R(core::array::from_fn(|r| vshlq_u32(v408.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v415 = lda_u64(add64(a0, cat_w(v412, R([vdupq_n_u32(0); 2]))), v350);
												v419 = lda_u64(add64(a0, cat_w(add_r(v412, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v422 = shrv64(v415, and_r(lo::<2, 4>(cat_w(and_r(v410, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v423 = shl64(v419, (1u64 as u32) % 64);
												v431 = bsl_w(v350, add64(v51, and_r(orr_r(v422, shlv64(v423, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v410), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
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
												v440 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v441 = cat_w(v440, R([vdupq_n_u32(0); 2]));
												v445 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v440, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v449 = cne_r(and_r(ge64(v441, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v450 = bic_r(v351, v449);
												v451 = bsl_w(v450, v445, splat64(18446744073709551615u64 as u64));
												v455 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v456 = cat_w(v455, R([vdupq_n_u32(0); 2]));
												v457 = add_r(a1, splat(56u32 as u32));
												v460 = lda_u32(add64(a0, cat_w(v457, R([vdupq_n_u32(0); 2]))), v351);
												v462 = v460;
												v463 = and_r(v457, splat(v81 as u32));
												v465 = add_r(v463, mul_r(v462, splat(8u32 as u32)));
												v470 = shl64(add64(shr64(add64(mul64(v456, v47), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v471 = shr64(v39, (7u64 as u32) % 64);
												v472 = mul64(v471, v47);
												v474 = lo::<2, 4>(shr64(v472, (6u64 as u32) % 64));
												v476 = and_r((lo::<2, 4>(v472)), splat(63u32 as u32));
												v478 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v474.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v481 = lda_u64(add64(a0, cat_w(v478, R([vdupq_n_u32(0); 2]))), v351);
												v485 = lda_u64(add64(a0, cat_w(add_r(v478, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v488 = shrv64(v481, and_r(lo::<2, 4>(cat_w(and_r(v476, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v489 = shl64(v485, (1u64 as u32) % 64);
												v495 = and_r(orr_r(v488, shlv64(v489, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v476), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61);
												v497 = add64(v470, mul64(v471, v441));
												v499 = lo::<2, 4>(shr64(v497, (6u64 as u32) % 64));
												v501 = and_r((lo::<2, 4>(v497)), splat(63u32 as u32));
												v503 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v499.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v506 = lda_u64(add64(a0, cat_w(v503, R([vdupq_n_u32(0); 2]))), v351);
												v510 = lda_u64(add64(a0, cat_w(add_r(v503, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v513 = shrv64(v506, and_r(lo::<2, 4>(cat_w(and_r(v501, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v514 = shl64(v510, (1u64 as u32) % 64);
												v520 = and_r(orr_r(v513, shlv64(v514, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v501), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v451);
												v521 = and_r(v520, splat64(127u64 as u64));
												v522 = shr64(v520, (7u64 as u32) % 64);
												v525 = add64(v522, mul64(and_r(v39, splat64(127u64 as u64)), v521));
												v530 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v521)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v534 = cne_r(and_r(ge64(v521, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v535 = bic_r(v351, v534);
												v536 = bsl_w(v535, v530, splat64(18446744073709551615u64 as u64));
												v538 = lo::<2, 4>(shr64(v525, (6u64 as u32) % 64));
												v540 = and_r((lo::<2, 4>(v525)), splat(63u32 as u32));
												v542 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v538.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v545 = lda_u64(add64(a0, cat_w(v542, R([vdupq_n_u32(0); 2]))), v351);
												v549 = lda_u64(add64(a0, cat_w(add_r(v542, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v552 = shrv64(v545, and_r(lo::<2, 4>(cat_w(and_r(v540, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v553 = shl64(v549, (1u64 as u32) % 64);
												v559 = and_r(orr_r(v552, shlv64(v553, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v540), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v536);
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
			v71 = iad459fdf1b96b1f2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v33, a1, a2);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `perm_span`, called.
pub(super) unsafe fn i9068ca621a4b61de(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i282f60a35053db8f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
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
			v32 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `bloom_x`, called.
pub(super) unsafe fn i909392f6eb458546(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v21: R<2>;
	let mut v53: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	(v12, v13, v14, v15, v16) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v12);
			if v17 {
				v25 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v27 = clt_r(v13, splat(v25 as u32));
				v28 = and_r(v12, v27);
				v29 = any(&v28);
				if v29 {
					v33 = add_r(splat(64u32 as u32), mul_r(v13, splat(16u32 as u32)));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v28, v33), 1);
					v37 = ceq_r(v36, splat(16u32 as u32));
					v38 = v37;
					v39 = and_r(v28, v38);
					v41 = bsl_r(v39, sub_r(v14, splat(1u32 as u32)), v14);
					v44 = bsl_r(v39, ceq_r(v14, splat(0u32 as u32)), v37);
					v45 = and_r(v28, v44);
					v46 = bsl_r(v45, v13, v15);
					v47 = orr_r(v16, v45);
					v48 = bic_r(v28, v47);
					v49 = any(&v48);
					if v49 {
						v53 = bsl_r(v48, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16) = (v48, v53, v41, v46, v47);
						continue 'l1;
					} else {
						(v19, v20) = (v47, v46);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v1, v19);
		return bsl_r(v21, splat(4294967295u32 as u32), v20);
	}
}

/// `runs_claim`, called.
pub(super) unsafe fn i909a05587015e102(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v9 = (l64(a0)[first(&v3) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v16 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
				v18 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words2(splat(a1 as u32)); let ys = [0; 8]; let b = bits(&v3); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v19 = add_r(v18, splat(a1 as u32));
				v21 = cgt_r(v19, v16);
				v22 = and_r(v3, v21);
				v23 = any(&v22);
				if v23 {
					v29 = add64(a0, splat64(340u64 as u64));
					v31 = cgt_r(v18, v16);
					v32 = bic_r(v22, v31);
					{ let a = l64(v29); let xs = words2(sub_r(v19, bsl_r(v32, v16, v18))); let ys = [0; 8]; let b = bits(&v22); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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
			v25 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `phase_ixplace`, called.
pub(super) unsafe fn i90bd2822d63e6fbd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v7: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v138: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v182: R<4>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v162: R<2>;
	v7 = k;
	v28 = fla((cx.fp as u64).wrapping_add(3584), 480);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v7, 480);
	v30 = fla((cx.fp as u64).wrapping_add(3804), 480);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v32 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v31); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v33 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v34 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v35 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
	v37 = cge_r(v32, v35);
	v38 = and_r(v7, v37);
	v39 = bic_r(v7, v38);
	v40 = any(&v39);
	if v40 {
		'b7: {
			v42 = ia7500de9eb9d10a7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v39, a0, v28, v32);
			v43 = lda_u64(a1, v39);
			v48 = lda_u32(add64(v43, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v39);
			v49 = fla((cx.fp as u64).wrapping_add(3588), 480);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 480);
			v52 = cge_r(v32, v50);
			v53 = and_r(v39, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v57 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
					v58 = bsl_r(v53, { let w0 = words2(v48); let w1 = words2(v57); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v59 = add_r(v42, splat(40u32 as u32));
					v62 = cat_w(and_r(v59, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v65 = lda_u32(add64(a0, cat_w(v59, R([vdupq_n_u32(0); 2]))), v53);
					v69 = lo::<2, 4>(add64(v62, mul64(sx64(v65), splat64((4i64 as i64) as u64))));
					v73 = add64(a0, cat_w(add_r(v69, mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 2])));
					v74 = fla((cx.fp as u64).wrapping_add(3808), 480);
					v75 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 480);
					sta_u32(v73, v53, add_r(v75, v58));
					v78 = add_r(v42, splat(72u32 as u32));
					v82 = lda_u32(add64(a0, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					v84 = cne_r(v82, splat(0u32 as u32));
					v85 = and_r(v53, v84);
					v86 = any(&v85);
					if v86 {
						v95 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v98 = lda_u32(add64(a0, cat_w(v78, R([vdupq_n_u32(0); 2]))), v85);
						v104 = add64(a0, cat_w((lo::<2, 4>(add64(v95, mul64(sx64(v98), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v106 = add64(v104, cat_w(v34, R([vdupq_n_u32(0); 2])));
						v107 = add64(v28, splat64(232u64 as u64));
						v108 = add64(v28, splat64(56u64 as u64));
						v109 = cat_w(v32, R([vdupq_n_u32(0); 2]));
						v111 = add64(v108, mul64(v109, splat64(32u64 as u64)));
						v112 = add64(v28, splat64(16u64 as u64));
						v115 = lda_u32(add64(v112, mul64(v109, splat64(4u64 as u64))), v85);
						v116 = ie356137d16c81577(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v85, v107, v58, v111, v115);
						sta_u8(v106, v85, and_r(v116, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v121 = add_r(v42, splat(56u32 as u32));
					v125 = lda_u32(add64(a0, cat_w(add_r(v121, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = and_r(v53, v127);
					v132 = and_r(v126, ceq_r(and_r(v34, splat(63)), splat(0u32 as u32)));
					v133 = and_r(v53, v132);
					v134 = any(&v133);
					if v134 {
						v138 = cat_w(and_r(v121, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v141 = lda_u32(add64(a0, cat_w(v121, R([vdupq_n_u32(0); 2]))), v133);
						v145 = lo::<2, 4>(add64(v138, mul64(sx64(v141), splat64((8i64 as i64) as u64))));
						v150 = add64(a0, cat_w(add_r(v145, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2])));
						v151 = add64(v28, splat64(232u64 as u64));
						v152 = add64(v28, splat64(56u64 as u64));
						v157 = lda_u32(add64(add64(v152, mul64(cat_w(v32, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), splat64(0u64 as u64)), v133);
						v158 = ife86544aec6f8fdb(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v133, v151, v58, v157);
						sta_u64(v150, v133, v158);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v162 = orr_r(v38, v53);
				v89 = v162;
				break 'b7;
			} else {
				v89 = v38;
				break 'b7;
			}
		}
		v90 = bic_r(v39, v89);
		v91 = any(&v90);
		if v91 {
			v164 = fla((cx.fp as u64).wrapping_add(21760), 480);
			cpyb((cx.fp as u64).wrapping_add(21760), (cx.fp as u64).wrapping_add(3584), &v90, 480);
			v166 = ia7500de9eb9d10a7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v90, a0, v164, v32);
			v170 = lda_u32(add64(a0, cat_w(add_r(v166, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
			v172 = cne_r(v170, splat(0u32 as u32));
			v173 = and_r(v90, v172);
			v174 = orr_r(v89, v173);
			v175 = bic_r(v90, v174);
			v176 = any(&v175);
			if v176 {
				v179 = add_r(v42, splat(40u32 as u32));
				v180 = (!3u32);
				v182 = cat_w(and_r(v179, splat(v180 as u32)), R([vdupq_n_u32(0); 2]));
				v185 = lda_u32(add64(a0, cat_w(v179, R([vdupq_n_u32(0); 2]))), v175);
				v189 = lo::<2, 4>(add64(v182, mul64(sx64(v185), splat64((4i64 as i64) as u64))));
				v190 = mul_r(splat(4u32 as u32), v34);
				v193 = add64(a0, cat_w(add_r(v189, v190), R([vdupq_n_u32(0); 2])));
				v194 = fla((cx.fp as u64).wrapping_add(3808), 480);
				v195 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 480);
				v196 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
				sta_u32(v193, v175, add_r(v195, bsl_r(v175, { let w0 = words2(v48); let w1 = words2(v196); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
				v200 = add_r(v42, splat(48u32 as u32));
				v202 = cat_w(and_r(v200, splat(v180 as u32)), R([vdupq_n_u32(0); 2]));
				v205 = lda_u32(add64(a0, cat_w(v200, R([vdupq_n_u32(0); 2]))), v175);
				v212 = add64(a0, cat_w(add_r((lo::<2, 4>(add64(v202, mul64(sx64(v205), splat64((4i64 as i64) as u64))))), v190), R([vdupq_n_u32(0); 2])));
				v213 = lda_u64(a1, v175);
				v215 = lda_u32(add64(a1, splat64(20u64 as u64)), v175);
				v220 = lda_u64(add64(v213, cat_w(add_r(v215, mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 2]))), v175);
				v222 = lo::<2, 4>(shr64(v220, (32u64 as u32) % 64));
				sta_u32(v212, v175, and_r(v222, splat(((!1u32)) as u32)));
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

/// `sk_clear`, called.
pub(super) unsafe fn i90c0073134bfc289(cx: Cx, k: R<2>, a0: u64) {
	let mut v2: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `sk_group_steps`, called.
pub(super) unsafe fn i91005ab3f95b49de(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5: R<2>, a6: u32, a7: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v54: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v62: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v69: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v76: R<2>;
	let mut v117: R<2>;
	let mut v86: R<2>;
	let mut v77: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v90: R<4>;
	let mut v96: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v98: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v145: u32;
	let mut v112: R<4>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v21), 4);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = fla((cx.fp as u64).wrapping_add(3072), 8);
					v32 = cne_r(v30, splat(0u32 as u32));
					v33 = v32;
					v34 = bic_r(v3, v33);
					v36 = bsl_r(v34, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v37 = fla((cx.fp as u64).wrapping_add(3328), 8);
					id622937653b1a086(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, v36, a5, a6, a7);
					v39 = fla((cx.fp as u64).wrapping_add(8704), 8);
					cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(8704), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(3328), &v3, 8);
					v42 = ld_u32(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v44 = cne_r(v42, splat(0u32 as u32));
					v45 = and_r(v3, v44);
					v46 = bic_r(v3, v44);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v49 = bsl_r(v46, v19, sub_r(v47, splat(1u32 as u32)));
					v50 = fla((cx.fp as u64).wrapping_add(3840), 8);
					v51 = and_r(v3, v33);
					v52 = any(&v51);
					if v52 {
						v59 = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2]));
						(v71, v72, v73) = (v51, v59, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v74 = any(&v71);
								if v74 {
									v80 = ge64(v72, splat64(128u64 as u64));
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										v86 = bsl_r(v81, add_r(v73, splat(1u32 as u32)), v73);
										if v82 {
											v90 = bsl_w(v81, shr64(v72, (7u64 as u32) % 64), v72);
											(v71, v72, v73) = (v81, v90, v86);
											continue 'l7;
										} else {
											v76 = v86;
											break 'b15;
										}
									} else {
										v76 = v73;
										break 'b15;
									}
								} else {
									v76 = v73;
									break 'b15;
								}
							}
							v77 = cat_w(v30, R([vdupq_n_u32(0); 2]));
							(v93, v94, v95) = (v51, v77, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v96 = any(&v93);
									if v96 {
										v102 = ge64(v94, splat64(128u64 as u64));
										v103 = and_r(v93, v102);
										v104 = any(&v103);
										if v104 {
											v108 = bsl_r(v103, add_r(v95, splat(1u32 as u32)), v95);
											if v104 {
												v112 = bsl_w(v103, shr64(v94, (7u64 as u32) % 64), v94);
												(v93, v94, v95) = (v103, v112, v108);
												continue 'l19;
											} else {
												v98 = v108;
												break 'b27;
											}
										} else {
											v98 = v95;
											break 'b27;
										}
									} else {
										v98 = v95;
										break 'b27;
									}
								}
								v99 = add_r(v76, v98);
								v62 = v99;
								break 'b8;
							}
						}
					} else {
						v62 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v63 = bsl_r(v34, splat(0u32 as u32), v62);
					v64 = fla((cx.fp as u64).wrapping_add(4096), 8);
					ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, v63, a5, a6, a7);
					v66 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(8192), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(4096), &v3, 8);
					v69 = (a2 != 0u64);
					if v69 {
						v117 = v32;
						break 'b16;
					} else {
						v117 = splat(if v69 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v118 = v117;
					v119 = and_r(v3, v118);
					v120 = any(&v119);
					if v120 {
						v122 = add_r(splat(a3 as u32), v20);
						v123 = ld_u32(((cx.fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v124 = add_r(v122, v123);
						v127 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a2, v124, cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2])));
						v129 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a2, v127, cat_w(v30, R([vdupq_n_u32(0); 2])));
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v132 = fla((cx.fp as u64).wrapping_add(3844), 8);
				v133 = ld_u32(((cx.fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v134 = add_r(v20, v133);
				v135 = fla((cx.fp as u64).wrapping_add(3076), 8);
				v136 = ld_u32(((cx.fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v138 = cne_r(v136, splat(0u32 as u32));
				v139 = and_r(v3, v138);
				v140 = ld_u32(((cx.fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v142 = bsl_r(v139, sub_r(v140, splat(1u32 as u32)), v19);
				v143 = any(&v3);
				if v143 {
					v145 = v18.wrapping_add(a6);
					if v143 {
						if ((v145 < a1)) {
							(v18, v19, v20) = (v145, v142, v134);
							continue 'l3;
						} else {
							v54 = v134;
							break 'b4;
						}
					} else {
						v54 = v134;
						break 'b4;
					}
				} else {
					v54 = v134;
					break 'b4;
				}
			}
		} else {
			v54 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `change_rows_header_inner`, called.
pub(super) unsafe fn i910b048941900e15(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id7434d327b2510db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `src_of`, called.
pub(super) unsafe fn i910d46b8baf53b6f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: u64;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v72: R<4>;
	let mut v73: u32;
	let mut v74: R<4>;
	let mut v75: u32;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v86: R<4>;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v95: R<4>;
	let mut v127: u32;
	v6 = k;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 216);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 216), [(a0 as u64); 8], &v6, 176);
	v20 = fla((cx.fp as u64).wrapping_add(6584), 216);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v22);
	{ let i = words2(iota(0)); stj_u64(v6, splat64(v23.wrapping_add(432u64) as u64), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v27 = fla((cx.fp as u64).wrapping_add(6576), 216);
		v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v29);
		{ let i = words2(iota(0)); stj_u64(v6, splat64(v30 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v33 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u64(v6, add64(v33, splat64(344u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v37 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v37 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(6612), 216);
		v40 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		v42 = lda_u32(add64(v40, splat64(336u64 as u64)), v6);
		v44 = lda_u32(add64(v40, splat64(332u64 as u64)), v6);
		v46 = clt_r(v42, v44);
		v47 = bic_r(v6, v46);
		{ let i = words2(iota(0)); stj_u32(v6, bsl_r(v47, v44, v42), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v50 = fla((cx.fp as u64).wrapping_add(6600), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v52 = fla((cx.fp as u64).wrapping_add(6604), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v54 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	} else {
		v57 = (cx.fp as u64).wrapping_add(13312);
		core::ptr::copy((a2 as u64) as *const u8, (v57 as u64) as *mut u8, 20);
		v59 = fla((cx.fp as u64).wrapping_add(6576), 216);
		{ let i = words2(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v61 = fla((cx.fp as u64).wrapping_add(6600), 216);
		v62 = (((v57 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v64 = fla((cx.fp as u64).wrapping_add(6604), 216);
		v65 = (cx.fp as u64).wrapping_add(13316);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v66 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v68 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v69 = (cx.fp as u64).wrapping_add(13320);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v70 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v72 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v73 = (((v57 as u64)) as *const u32).read_unaligned();
		v74 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v73 as u32));
		v75 = (((v57 as u64)) as *const u32).read_unaligned();
		v76 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v75 as u32));
		v78 = lda_u32(add64(v76, splat64(328u64 as u64)), v6);
		v80 = ceq_r(v78, splat(810440018u32 as u32));
		v81 = bic_r(v6, v80);
		{ let i = words2(iota(0)); stj_u64(v6, add64(v74, cat_w(bsl_r(v81, splat(432u32 as u32), splat(344u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v86 = fla((cx.fp as u64).wrapping_add(6612), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v88 = (((v57 as u64)) as *const u32).read_unaligned();
		(v90, v91, v92) = (v6, 0u32, splat(v88 as u32));
		'l3: loop {
			'b8: {
				v93 = any(&v90);
				if v93 {
					v98 = (((v65 as u64)) as *const u32).read_unaligned();
					v100 = splat(if ((v91 < v98)) { u32::MAX } else { 0 });
					v101 = and_r(v90, v100);
					v102 = any(&v101);
					if v102 {
						v105 = fla((cx.fp as u64).wrapping_add(14592), 80);
						v106 = fla((cx.fp as u64).wrapping_add(17152), 80);
						ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, a0, v92);
						v108 = fla((cx.fp as u64).wrapping_add(35840), 80);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v101, 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(17152), &v101, 80);
						v111 = fla((cx.fp as u64).wrapping_add(14640), 80);
						v112 = ld_u32(((cx.fp as u64).wrapping_add(14640)) as *const u8, iota(0), 80);
						v113 = fla((cx.fp as u64).wrapping_add(14636), 80);
						v114 = ld_u32(((cx.fp as u64).wrapping_add(14636)) as *const u8, iota(0), 80);
						v115 = sub_r(v112, v114);
						v116 = ib1f84f8a683b9341(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, v105);
						v117 = add_r(v115, v116);
						v118 = ld_u32(((cx.fp as u64).wrapping_add(6612)) as *const u8, iota(0), 216);
						{ let i = words2(iota(0)); stj_u32(v101, add_r(v118, v117), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
						v121 = fla((cx.fp as u64).wrapping_add(14644), 80);
						v122 = ld_u32(((cx.fp as u64).wrapping_add(14644)) as *const u8, iota(0), 80);
						v123 = bsl_r(v101, v122, v92);
						if v102 {
							v127 = if any(&v101) { v91.wrapping_add(1u32) } else { v91 };
							(v90, v91, v92) = (v101, v127, v123);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v95 = fla((cx.fp as u64).wrapping_add(19968), 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
			return ;
		}
	}
}

/// `intern_made_scan_items_inner`, called.
pub(super) unsafe fn i9110713aa7a0353c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `span_set`, called.
pub(super) unsafe fn i9138ecd1836eb6b6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `wv_doc`, called.
pub(super) unsafe fn i91c0ea4b911f07e5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	v1 = k;
	v16 = fla((cx.fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v20 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32))));
	v23 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v20), 1);
	v25 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<2, 4>(v23)));
	v28 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32))));
	v31 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v28), 1);
	v34 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32))));
	v37 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v34), 1);
	v39 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<2, 4>(v37)));
	v42 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32))));
	v45 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v42), 1);
	v48 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32))));
	v51 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v48), 1);
	v54 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32))));
	v57 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v54), 1);
	v59 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<2, 4>(v57)));
	v60 = fla((cx.fp as u64).wrapping_add(25344), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v25, v31), |j| (((cx.fp as u64).wrapping_add(25344)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(25352), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v39, v45), |j| (((cx.fp as u64).wrapping_add(25352)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(25360), 176);
	{ let i = words2(iota(0)); stj_u64(v1, v59, |j| (((cx.fp as u64).wrapping_add(25360)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(25368), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(25368)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = fla((cx.fp as u64).wrapping_add(25376), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(25376)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v74 = ld_u64(((cx.fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	i87dee815de6aeb53(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((cx.fp as u64).wrapping_add(31232), 176);
	cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((cx.fp as u64).wrapping_add(6688), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(6688)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v84 = fla((cx.fp as u64).wrapping_add(17920), 176);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `k0_pass_clear_items_inner`, called.
pub(super) unsafe fn i91c8eeab7ff7fecc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ib7a655649a6d2460(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i91d0881b6bd0657c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `rr_leaf`, called.
pub(super) unsafe fn i91dad9e8d75221c5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(40u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `ic_lower_bound`, called.
pub(super) unsafe fn i92240420455c8599(cx: Cx, k: R<2>, a0: u64, a1: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, splat64(a1 as u64));
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `k0_pass_header_items_inner`, called.
pub(super) unsafe fn i9224e0eb2945d403(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_scan_items`'s chunk of every lane.
pub(super) unsafe fn i92325193d670e214(cx: Cx) {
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
	i40082c84576b26ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i9280f67b232634ce(cx: Cx) {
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
	i0dd91b156a77710c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `semi_key`, called.
pub(super) unsafe fn i928d4b062c8e7dec(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a1)[first(&v2) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v2) & 7] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = ic4b7aebd95b331bb(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
			v28 = v27;
			v29 = and_r(v2, v28);
			v30 = bic_r(v2, v29);
			v31 = any(&v30);
			if v31 {
				v37 = ic4b7aebd95b331bb(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, a2, false, a3, a4);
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
			v33 = i156dea8bbb12c090(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, v15, a2, a3, v20);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `ch_arg`, called.
pub(super) unsafe fn i92bc50c0200f94be(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: i64, a4: i64, a5: R<4>) -> R<2> {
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
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v23 = fla((cx.fp as u64).wrapping_add(19968), 368);
			i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v0, 368);
			v28 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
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
								v49 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v18, v33);
								v50 = fla((cx.fp as u64).wrapping_add(39168), 80);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v49);
								v52 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v45, 80);
								v54 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, v50, v33, splat(2u32 as u32));
								v55 = eq64(v54, splat64(a3 as u64));
								v56 = v55;
								v57 = and_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v61 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v61);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v57, 80);
									v64 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, v50, v33, splat(3u32 as u32));
									v66 = bsl_r(v57, eq64(v64, splat64(a4 as u64)), v55);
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
									v74 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v71, 80);
									v77 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, v50, v33, splat(4u32 as u32));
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
									v87 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v50, v33, splat(5u32 as u32));
									v92 = bsl_r(v84, (lo::<2, 4>(v90)), v34);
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
								v101 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v98, v22);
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

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn i92c112b6144c6cff(cx: Cx) {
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
	id1b87115601db7e5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `atoms_end`, called.
pub(super) unsafe fn i9300ae6803aad0d9(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 2]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `merge_places`'s chunk of every lane.
pub(super) unsafe fn i9315dd70f1e36bff(cx: Cx) {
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
	icd94c55e50c8e0a4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

