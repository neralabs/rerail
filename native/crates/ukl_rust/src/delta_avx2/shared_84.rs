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
pub(super) unsafe fn if2c05e06174db985(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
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
		v33 = (l64(a0)[first(&v8)] as u64);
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

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2df88970eb5e1a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v139: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a2), 1);
		v37 = fla(cx.fp as u64 + 10496, 4);
		{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v39 = ceq_r(v36, splat(2u32 as u32));
		v40 = v39;
		v41 = and_r(v5, v40);
		v42 = bic_r(v5, v40);
		v43 = any(&v41);
		if v43 {
			v45 = fla(cx.fp as u64 + 10240, 4);
			v46 = i640bd0a4c8d2b34e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v41, splat64(a0 as u64), a2, v45, v37);
			v49 = v46;
			break 'b3;
		} else {
			v49 = splat(v15 as u32);
			break 'b3;
		}
	}
	'b6: {
		v50 = bsl_r(v42, splat(4294967295u32 as u32), v49);
		v52 = cne_r(v50, splat(4294967295u32 as u32));
		v53 = and_r(v5, v52);
		v54 = any(&v53);
		if v54 {
			v56 = i1aba7474d6edecb4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v53, a0, a2, v50, a3, a4);
			(v59, v60) = (v53, v56);
			break 'b6;
		} else {
			(v59, v60) = (v12, splat(v15 as u32));
			break 'b6;
		}
	}
	'b11: {
		v61 = bic_r(v5, v59);
		v62 = any(&v61);
		if v62 {
			'b12: {
				v66 = orr_r(ceq_r(v36, splat(1u32 as u32)), v39);
				v67 = and_r(v61, v66);
				v68 = any(&v67);
				if v68 {
					v73 = if06cf368fc44c8ab(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a2, false, a3, a4);
					v74 = bsl_r(v67, v73, v60);
					v75 = orr_r(v59, v67);
					(v78, v79) = (v75, v74);
					break 'b12;
				} else {
					(v78, v79) = (v59, v60);
					break 'b12;
				}
			}
			v80 = bic_r(v61, v78);
			v81 = any(&v80);
			if v81 {
				'b17: {
					v84 = ceq_r(v36, splat(7u32 as u32));
					v85 = and_r(v80, v84);
					v86 = bic_r(v80, v84);
					v87 = any(&v85);
					if v87 {
						v90 = fla(cx.fp as u64 + 10240, 4);
						v91 = ide43d72e06a2d4d9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v85, a0, a1, a2);
						v92 = v91;
						v93 = bic_r(v85, v92);
						{ let i = words1(iota(0)); stj_u32(v85, bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v98 = any(&v86);
					if v98 {
						'b23: {
							v100 = ceq_r(v36, splat(4u32 as u32));
							v101 = v100;
							v102 = and_r(v86, v101);
							v103 = any(&v102);
							if v103 {
								v115 = add_r(a2, splat(12u32 as u32));
								v118 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v102, v115), 1);
								v122 = bsl_r(v102, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v100);
								v125 = v122;
								break 'b23;
							} else {
								v125 = v100;
								break 'b23;
							}
						}
						'b31: {
							v126 = v125;
							v127 = and_r(v86, v126);
							v128 = bic_r(v86, v126);
							v129 = any(&v127);
							if v129 {
								'b32: {
									v131 = fla(cx.fp as u64 + 10240, 4);
									v132 = i43e5c7e43a0d8458(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, a0, a2, 0u32);
									v133 = ceq_r(v132, R([vdupq_n_u32(0); 1]));
									v134 = v133;
									v135 = and_r(v127, v134);
									v136 = any(&v135);
									if v136 {
										v141 = i43e5c7e43a0d8458(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v135, a0, a2, 1u32);
										v143 = bsl_r(v135, ceq_r(v141, R([vdupq_n_u32(0); 1])), v133);
										v146 = v143;
										break 'b32;
									} else {
										v146 = v133;
										break 'b32;
									}
								}
								v147 = v146;
								v148 = bic_r(v127, v147);
								{ let i = words1(iota(0)); stj_u32(v127, bsl_r(v148, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v139 = any(&v128);
						if v139 {
							'b37: {
								v154 = orr_r(ceq_r(v36, splat(3u32 as u32)), v100);
								v155 = and_r(v128, v154);
								v156 = bic_r(v128, v154);
								v157 = any(&v155);
								if v157 {
									v160 = fla(cx.fp as u64 + 10240, 4);
									v161 = i900578b46e577160(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, a2, true, 0u64, 0u32);
									v162 = cgt_r(v161, splat(0u32 as u32));
									v163 = add_r(a2, splat(12u32 as u32));
									v166 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v155, v163), 1);
									v170 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v173 = cne_r(and_r(v162, splat(1)), v170);
									v174 = bic_r(v155, v173);
									{ let i = words1(iota(0)); stj_u32(v155, bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v179 = any(&v156);
							if v179 {
								v181 = fla(cx.fp as u64 + 10240, 4);
								v182 = add_r(a2, splat(12u32 as u32));
								v185 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v156, v182), 1);
								v186 = and_r(v185, splat(255u32 as u32));
								v188 = i441e4226f1ccdb66(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, a0, add_r(a2, splat(32u32 as u32)));
								v190 = i441e4226f1ccdb66(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, a0, add_r(a2, splat(48u32 as u32)));
								v191 = ib3f1a1786111700a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, v186, v188, v190);
								v192 = v191;
								v193 = bic_r(v156, v192);
								{ let i = words1(iota(0)); stj_u32(v156, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b22;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b28: {
					v106 = fla(cx.fp as u64 + 10240, 4);
					v107 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(8 * r))));
					v108 = ceq_r(v107, splat(1u32 as u32));
					v111 = and_r(v108, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
					v112 = and_r(v80, v111);
					v113 = any(&v112);
					if v113 {
						i4e9d7176605d0c6b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v112, v31, v33, a3, a4, (1i64 as i32), 4294967295u32, 0u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(8 * r))));
				v202 = bsl_r(v80, v201, v79);
				v71 = v202;
				break 'b11;
			} else {
				v71 = v79;
				break 'b11;
			}
		} else {
			v71 = v60;
			break 'b11;
		}
	}
	return v71;
}

/// `chains_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if30568e72e9e20b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v111: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v127: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	v8 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64 + 7936);
	v56 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64 + 53248);
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
	v61 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v8, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v8, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v83 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v88 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v89 = cge_r(v83, splat(v88 as u32));
			v90 = v89;
			v91 = bic_r(v8, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v95 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v96 = (v95 != 0u32);
					if v96 {
						v111 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v107 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v109 = bsl_r(v91, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v96 { u32::MAX } else { 0 }));
						v111 = v109;
						break 'b8;
					}
				}
				v112 = bsl_r(v91, v111, v89);
				v99 = v112;
				break 'b7;
			} else {
				v99 = v89;
				break 'b7;
			}
		}
		v100 = v99;
		v101 = and_r(v8, v100);
		v102 = bic_r(v8, v101);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v114 = fla(cx.fp as u64 + 19968, 216);
				v115 = fla(cx.fp as u64 + 26880, 216);
				v117 = splat(if ((v72 == v72)) { u32::MAX } else { 0 });
				v118 = bic_r(v102, v117);
				v119 = any(&v118);
				if v119 {
					i862537cc68cb9a89(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v102, splat64(v55 as u64), splat64(v72 as u64));
					v123 = fla(cx.fp as u64 + 51200, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 51200), iota(0), 216), &v102, 216);
					break 'b13;
				} else {
					i79d6097bbbc7b6ed(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v102, v55, v72);
					v127 = (cx.fp as u64 + 51200);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v127 as u64); 8], &v102, 216);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v102, 216);
			v132 = (((v69.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v102, v55, v132);
			v135 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v83));
			v138 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v102, v135), 1);
			v139 = add_r(v135, splat(4u32 as u32));
			v142 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v102, v139), 1);
			v144 = (((v133.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			(v146, v147, v148) = (v102, splat(0u32 as u32), v101);
			'l14: loop {
				v149 = any(&v146);
				if v149 {
					v152 = clt_r(v147, v142);
					v153 = and_r(v146, v152);
					v154 = any(&v153);
					if v154 {
						'b21: {
							v159 = add_r(splat(v144 as u32), mul_r(splat(4u32 as u32), add_r(v138, v147)));
							v162 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v153, v159), 1);
							v163 = ifb864e6bce4b85ee(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v153, v114, splat64(v133 as u64), v83, v147, v162, splat64(0u64 as u64), splat(0u32 as u32), false);
							v165 = cne_r(v163, splat(0u32 as u32));
							v166 = and_r(v153, v165);
							v167 = any(&v166);
							if v167 {
								v170 = add_r(v135, splat(12u32 as u32));
								{ let i = words1(v170); stj_u32(v166, v163, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v174 = orr_r(v148, v166);
								v177 = v174;
								break 'b21;
							} else {
								v177 = v148;
								break 'b21;
							}
						}
						v178 = bic_r(v153, v177);
						v179 = any(&v178);
						if v179 {
							v182 = bsl_r(v178, add_r(v147, splat(1u32 as u32)), v147);
							(v146, v147, v148) = (v178, v182, v177);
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
}

/// `ow_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3891ef8718aeb2a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v16: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v0 = k;
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(v11, v12, v13) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(v12, a3);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v27 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v20, v12), 4);
					v28 = ib6d9e84d2bb02715(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, a0, a1, v27);
					v30 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, v9, 0u32, v13, v28);
					v31 = bsl_w(v20, v30, v13);
					if v21 {
						v35 = bsl_r(v20, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v20, v35, v31);
						continue 'l1;
					} else {
						v16 = v31;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3a0ac5860490a87(cx: Cx) {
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
	i29a19bc7b3c0c6c6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3bb9de0bfaf2e15(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a2);
		v19 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v21 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v19)));
		v27 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v33 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v35 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v33)));
		v41 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v47 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v53 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v55 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v53)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v57 = (l64(v21)[first(&v0)] as u64);
		v59 = eq64(v21, splat64(v57 as u64));
		v60 = bic_r(v0, v59);
		v61 = (l64(v35)[first(&v0)] as u64);
		v63 = eq64(v35, splat64(v61 as u64));
		v64 = bic_r(v0, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(v55)[first(&v0)] as u64);
		v68 = eq64(v55, splat64(v66 as u64));
		v69 = bic_r(v0, v68);
		v70 = orr_r(v65, v69);
		v71 = (l64(a3)[first(&v0)] as u64);
		v73 = eq64(a3, splat64(v71 as u64));
		v74 = bic_r(v0, v73);
		v75 = orr_r(v70, v74);
		v76 = any(&v75);
		if v76 {
			i4a02cee0c78bd8c8(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a3);
			v79 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i584c3b907be582f8(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, v71);
			v83 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v86 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `probe_past`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if404737abe4c6f5b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v14: i64;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(352u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		v9 = (v8 != 4294967295u32);
		if v9 {
			v11 = (((v7 as u64)) as *const u32).read_unaligned();
			v12 = i52fde9814d58a8cf(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a1, a2, v11);
			v14 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
			v15 = ge64s(v12, splat64(v14 as u64));
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `consolidate_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4706b2a78a3ee65(cx: Cx) {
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
	ie6ca7bf5a1d98f6c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if48e2bf030296a06(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = i31ac96214b45afa3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4cf99c886564101(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v30 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla(cx.fp as u64 + 6216, 80);
		v32 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words1(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 6196, 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words1(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla(cx.fp as u64 + 6188, 80);
			v67 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v68 = i50ff94b51fcf463d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words1(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla(cx.fp as u64 + 6192, 80);
			v71 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words1(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla(cx.fp as u64 + 6200, 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words1(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla(cx.fp as u64 + 6204, 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words1(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 6168, 80);
			{ let i = words1(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 6176, 80);
			{ let i = words1(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 6184, 80);
			{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8704, 80);
			cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words1(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 6144, 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6152, 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 6160, 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 6188, 80);
		v126 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla(cx.fp as u64 + 6184, 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla(cx.fp as u64 + 6176, 80);
		v135 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words1(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla(cx.fp as u64 + 6192, 80);
		v152 = i16e0f0985e5c5e07(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words1(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla(cx.fp as u64 + 6196, 80);
		v155 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words1(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6200, 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words1(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 6204, 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `enc_dict`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if53db17f588c59ee(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v5: R<1>;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v53: R<2>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: u64;
	let mut v80: R<2>;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v94: R<2>;
	'b3: {
		v5 = k;
		v18 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const i64).read_unaligned();
		v21 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v26 = (cx.fp as u64 + 8192);
		v27 = (cx.fp as u64 + 15872);
		(((v27 as u64)) as *mut u32).write_unaligned(0u32);
		v29 = (cx.fp as u64 + 15876);
		(((v29 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = (cx.fp as u64 + 15880);
		(((v31 as u64)) as *mut u32).write_unaligned(0u32);
		v33 = (cx.fp as u64 + 15884);
		(((v33 as u64)) as *mut u32).write_unaligned(0u32);
		v35 = (cx.fp as u64 + 15888);
		(((v35 as u64)) as *mut u32).write_unaligned(v18);
		v37 = (cx.fp as u64 + 15896);
		(((v37 as u64)) as *mut i64).write_unaligned(v19);
		v39 = (cx.fp as u64 + 15904);
		(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v41 = (cx.fp as u64 + 15912);
		(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v43 = (cx.fp as u64 + 15920);
		(((v43 as u64)) as *mut u64).write_unaligned(1u64);
		v45 = (cx.fp as u64 + 15928);
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		v47 = (cx.fp as u64 + 17920);
		{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 64); }
		v49 = (cx.fp as u64 + 10240);
		{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 64); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v26 as u64) as *mut u8, 64); }
		if v21 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v62 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v64 = 64u32.wrapping_sub(((v62 as u32)));
				v65 = (v18 as u64);
				v70 = v65.wrapping_mul(((v64 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v71 = (a1 as u64);
				v76 = v71.wrapping_mul(((v23 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v70.wrapping_add(v76) >= v25)) {
					v80 = fla(cx.fp as u64 + 13312, 64);
					cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 8], &v5, 64);
					return ;
				} else {
					(((v26 as u64)) as *mut u32).write_unaligned(5u32);
					v84 = (cx.fp as u64 + 8196);
					(((v84 as u64)) as *mut u32).write_unaligned(v23);
					v86 = (cx.fp as u64 + 8200);
					(((v86 as u64)) as *mut u32).write_unaligned(v64);
					v88 = (cx.fp as u64 + 8204);
					(((v88 as u64)) as *mut u32).write_unaligned(a1);
					v90 = (cx.fp as u64 + 8240);
					(((v90 as u64)) as *mut u64).write_unaligned(v70);
					v92 = (cx.fp as u64 + 8248);
					(((v92 as u64)) as *mut u64).write_unaligned(v76);
					v94 = fla(cx.fp as u64 + 13312, 64);
					cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 8], &v5, 64);
					return ;
				}
			}
		}
	}
	v53 = fla(cx.fp as u64 + 13312, 64);
	cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 8], &v5, 64);
	return ;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if55dbd3095eafb51(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v37);
		v39 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
		v40 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v41 = add64(v39, splat64(12u64 as u64));
		v42 = lda_u32(v41, v3);
		v44 = cge_r(v42, v40);
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v49 = mul_r(splat(16u32 as u32), v42);
			sta_u32(v41, v46, v49);
			v51 = add64(v39, splat64(16u64 as u64));
			v52 = lda_u32(v51, v46);
			sta_u32(v51, v46, eor_r(v52, splat(1u32 as u32)));
			v56 = bsl_r(v46, clt_r(v49, v40), splat(if false { u32::MAX } else { 0 }));
			v59 = v56;
			break 'b6;
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v59;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if56775f03da66d59(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `k0_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if57d614049402f57(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 420u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5837f3931fea2e2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v19, v21);
			v33 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v37);
		v39 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v41 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = fla(cx.fp as u64 + 39936, 216);
				cpy(at((cx.fp as u64 + 39936), iota(0), 216), at((cx.fp as u64 + 7424), iota(0), 216), &v46, 216);
				v51 = fla(cx.fp as u64 + 40120, 216);
				v52 = ld_u64(((cx.fp as u64 + 40120)) as *const u8, iota(0), 216);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v46);
				v55 = add_r(v54, splat(8u32 as u32));
				v56 = fla(cx.fp as u64 + 25600, 216);
				v57 = (l64(v10)[first(&v46)] as u64);
				v59 = eq64(v10, splat64(v57 as u64));
				v60 = bic_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v67 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v57);
					v71 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v74 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v75 = fla(cx.fp as u64 + 32512, 216);
				if v61 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v78 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v57);
					v82 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				}
			}
			v86 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v87 = add_r(v74, v86);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v46, 64);
			v89 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v46);
			v92 = mul_r(v87, v91);
			v94 = cgt_r(v55, v92);
			v95 = bic_r(v46, v94);
			v97 = bsl_r(v46, bsl_r(v95, v92, v55), splat(0u32 as u32));
			v64 = v97;
			break 'b8;
		} else {
			v64 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v64;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5a8000cb5ae41ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v19, v21);
			v33 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v37);
		v39 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v41 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = fla(cx.fp as u64 + 39936, 216);
				cpy(at((cx.fp as u64 + 39936), iota(0), 216), at((cx.fp as u64 + 7424), iota(0), 216), &v46, 216);
				v51 = fla(cx.fp as u64 + 40120, 216);
				v52 = ld_u64(((cx.fp as u64 + 40120)) as *const u8, iota(0), 216);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v46);
				v55 = add_r(v54, splat(8u32 as u32));
				v56 = fla(cx.fp as u64 + 25600, 216);
				v57 = (l64(v10)[first(&v46)] as u64);
				v59 = eq64(v10, splat64(v57 as u64));
				v60 = bic_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v67 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v57);
					v71 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v74 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v75 = fla(cx.fp as u64 + 32512, 216);
				if v61 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v78 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v57);
					v82 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				}
			}
			v86 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v87 = add_r(v74, v86);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v46, 64);
			v89 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v46);
			v92 = mul_r(v87, v91);
			v94 = cgt_r(v55, v92);
			v95 = bic_r(v46, v94);
			v97 = bsl_r(v46, bsl_r(v95, v92, v55), splat(0u32 as u32));
			v64 = v97;
			break 'b8;
		} else {
			v64 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v64;
}

/// `sort_items`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5cd148277cb0246(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i36bfa3ccfe92901e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5e2d9be170ab347(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `merge_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5e8a1492f5b7402(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v271: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: u64;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v296: u64;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v318: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<2>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 115200);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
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
				v110 = fla(cx.fp as u64 + 19968, 216);
				v111 = fla(cx.fp as u64 + 26880, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v65, v68, false);
				v113 = fla(cx.fp as u64 + 118272, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 118272), iota(0), 216), &v98, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v98, 216);
				v116 = fla(cx.fp as u64 + 33792, 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v118);
				v120 = fla(cx.fp as u64 + 20180, 216);
				v121 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v122 = fla(cx.fp as u64 + 35840, 64);
				v124 = splat(if ((v119 == v119)) { u32::MAX } else { 0 });
				v125 = bic_r(v98, v124);
				v126 = any(&v125);
				if v126 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, splat64(v119 as u64), v121);
					v130 = fla(cx.fp as u64 + 101376, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 101376), iota(0), 64), &v98, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v119, v121);
					v134 = fla(cx.fp as u64 + 101376, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 101376), iota(0), 64), &v98, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v98, 64);
				v138 = (((v117 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v138);
				v140 = fla(cx.fp as u64 + 38144, 104);
				v142 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v142);
				v144 = fla(cx.fp as u64 + 98304, 64);
				cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v98, 64);
				v146 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v98);
				v149 = fla(cx.fp as u64 + 41472, 104);
				v151 = splat(if ((v143 == v143)) { u32::MAX } else { 0 });
				v152 = bic_r(v98, v151);
				v153 = (l64(v110)[first(&v98)] as u64);
				v155 = eq64(v110, splat64(v153 as u64));
				v156 = bic_r(v98, v155);
				v157 = orr_r(v152, v156);
				v158 = any(&v157);
				if v158 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, splat64(v143 as u64), v110, v148);
					v161 = fla(cx.fp as u64 + 124416, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 124416), iota(0), 104), &v98, 104);
					break 'b16;
				} else {
					ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v143, v153, v148);
					v165 = fla(cx.fp as u64 + 124416, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 124416), iota(0), 104), &v98, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v98, 104);
				v169 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v171 = lda_u32(add64(v169, splat64(20u64 as u64)), v98);
				v173 = clt_r(v79, v171);
				v174 = and_r(v98, v173);
				v175 = any(&v174);
				if v175 {
					i44e7de717610509e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v174, v110, v116, v140, splat64(v139 as u64), v79);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v98, 64);
				v181 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
				v183 = lda_u32(add64(v181, splat64(0u64 as u64)), v98);
				v185 = clt_r(v79, v183);
				v186 = and_r(v98, v185);
				v187 = any(&v186);
				if v187 {
					v189 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v190 = fla(cx.fp as u64 + 33808, 64);
					v191 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v186, 64);
					v193 = fla(cx.fp as u64 + 100352, 16);
					v194 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v186, v194, |j| (((cx.fp as u64 + 100352)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v196 = fla(cx.fp as u64 + 100360, 16);
					v197 = fla(cx.fp as u64 + 98328, 64);
					v198 = ld_u32(((cx.fp as u64 + 98328)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v186, v198, |j| (((cx.fp as u64 + 100360)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v200 = fla(cx.fp as u64 + 100364, 16);
					v201 = fla(cx.fp as u64 + 98348, 64);
					v202 = ld_u32(((cx.fp as u64 + 98348)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v186, v202, |j| (((cx.fp as u64 + 100364)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v204 = fla(cx.fp as u64 + 100864, 16);
					cpy(at((cx.fp as u64 + 100864), iota(0), 16), at((cx.fp as u64 + 100352), iota(0), 16), &v186, 16);
					v206 = fla(cx.fp as u64 + 44800, 16);
					cpy(at((cx.fp as u64 + 44800), iota(0), 16), at((cx.fp as u64 + 100864), iota(0), 16), &v186, 16);
					cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v186, 64);
					v209 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
					v211 = lda_u32(add64(v209, splat64(0u64 as u64)), v186);
					v212 = i468717418aa2d4c5(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v186, v206, v211, v79);
					sta_u32(add64(v189, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v212)), R([vdupq_n_u32(0); 1]))), v186, v79);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v220 = fla(cx.fp as u64 + 45312, 216);
				v221 = any(&v156);
				if v221 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v110);
					v224 = fla(cx.fp as u64 + 114176, 216);
					cpy(at((cx.fp as u64 + 45312), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v98, 216);
					break 'b25;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v153);
					v228 = fla(cx.fp as u64 + 114176, 216);
					cpy(at((cx.fp as u64 + 45312), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v98, 216);
					break 'b25;
				}
			}
			'b28: {
				v231 = ld_u32(((cx.fp as u64 + 45312)) as *const u8, iota(0), 216);
				v232 = fla(cx.fp as u64 + 52224, 216);
				if v221 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v110);
					v235 = fla(cx.fp as u64 + 114176, 216);
					cpy(at((cx.fp as u64 + 52224), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v98, 216);
					break 'b28;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v153);
					v239 = fla(cx.fp as u64 + 114176, 216);
					cpy(at((cx.fp as u64 + 52224), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v98, 216);
					break 'b28;
				}
			}
			v243 = ld_u32(((cx.fp as u64 + 52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v244 = add_r(v231, v243);
			cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v98, 64);
			v246 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
			v248 = lda_u32(add64(v246, splat64(4u64 as u64)), v98);
			v251 = clt_r(v79, mul_r(v244, v248));
			v252 = and_r(v98, v251);
			v253 = any(&v252);
			if v253 {
				'b33: {
					v255 = ld_u64(((cx.fp as u64 + 38144)) as *const u8, iota(0), 104);
					v256 = fla(cx.fp as u64 + 38168, 104);
					v257 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
					v258 = fla(cx.fp as u64 + 68352, 480);
					v259 = (l64(v110)[first(&v252)] as u64);
					v261 = eq64(v110, splat64(v259 as u64));
					v262 = bic_r(v252, v261);
					v264 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v265 = bic_r(v252, v264);
					v266 = orr_r(v262, v265);
					v267 = any(&v266);
					if v267 {
						ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v110, splat64(v139 as u64));
						v271 = fla(cx.fp as u64 + 135680, 480);
						cpy(at((cx.fp as u64 + 68352), iota(0), 480), at((cx.fp as u64 + 135680), iota(0), 480), &v252, 480);
						break 'b33;
					} else {
						ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v259, v139);
						v275 = fla(cx.fp as u64 + 135680, 480);
						cpy(at((cx.fp as u64 + 68352), iota(0), 480), at((cx.fp as u64 + 135680), iota(0), 480), &v252, 480);
						break 'b33;
					}
				}
				'b36: {
					v278 = fla(cx.fp as u64 + 59136, 288);
					v279 = (l64(v140)[first(&v252)] as u64);
					v281 = eq64(v140, splat64(v279 as u64));
					v282 = bic_r(v252, v281);
					v283 = (l64(v258)[first(&v252)] as u64);
					v285 = eq64(v258, splat64(v283 as u64));
					v286 = bic_r(v252, v285);
					v287 = orr_r(v282, v286);
					v288 = orr_r(v287, v265);
					v289 = any(&v288);
					if v289 {
						i5f7a50897e3d520e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v140, v258, splat64(v139 as u64));
						v292 = fla(cx.fp as u64 + 126464, 288);
						cpy(at((cx.fp as u64 + 59136), iota(0), 288), at((cx.fp as u64 + 126464), iota(0), 288), &v252, 288);
						break 'b36;
					} else {
						if1be9154bd37cd61(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v279, v283, v139);
						v296 = (cx.fp as u64 + 126464);
						cpy(at((cx.fp as u64 + 59136), iota(0), 288), [(v296 as u64); 8], &v252, 288);
						break 'b36;
					}
				}
				'b39: {
					v299 = fla(cx.fp as u64 + 83712, 216);
					v300 = any(&v262);
					if v300 {
						i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v110);
						v303 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 83712), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v252, 216);
						break 'b39;
					} else {
						ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v259);
						v307 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 83712), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v252, 216);
						break 'b39;
					}
				}
				'b42: {
					v310 = ld_u32(((cx.fp as u64 + 83712)) as *const u8, iota(0), 216);
					v311 = fla(cx.fp as u64 + 90624, 216);
					if v300 {
						i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v110);
						v314 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 90624), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v252, 216);
						break 'b42;
					} else {
						ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v259);
						v318 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 90624), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v252, 216);
						break 'b42;
					}
				}
				v322 = ld_u32(((cx.fp as u64 + 90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v323 = add_r(v310, v322);
				cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v252, 64);
				v325 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
				v327 = lda_u32(add64(v325, splat64(4u64 as u64)), v252);
				v329 = i5b537c3580ada32c(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v252, v278, mul_r(v323, v327), v79);
				sta_u32(add64(v255, cat_w(add_r(v257, mul_r(splat(4u32 as u32), v329)), R([vdupq_n_u32(0); 1]))), v252, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if60bc7b92c40ba46(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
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
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = if6abcc122fd716e3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zro(at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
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
			v32 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpy(at((cx.fp as u64 + 1536), iota(0), 8), at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
	return ;
}

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if616296da448ce73(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v91: R<1>;
	let mut v101: R<1>;
	v0 = k;
	v14 = (l64(a0)[first(&v0)] as u64);
	v16 = eq64(a0, splat64(v14 as u64));
	v17 = bic_r(v0, v16);
	v18 = (l64(a3)[first(&v0)] as u64);
	v20 = eq64(a3, splat64(v18 as u64));
	v21 = bic_r(v0, v20);
	v22 = orr_r(v17, v21);
	v23 = any(&v22);
	if v23 {
		v26 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v29 = lda_u32(add64(a0, cat_w(v26, R([vdupq_n_u32(0); 1]))), v0);
		(v33, v34) = (v0, splat(0u32 as u32));
		'l3: loop {
			v35 = any(&v33);
			if v35 {
				v38 = clt_r(v34, v29);
				v39 = and_r(v33, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v43 = add_r(v26, splat(4u32 as u32));
						v44 = mul_r(splat(5u32 as u32), v34);
						v50 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
						v52 = cne_r(v50, a2);
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v53);
						v55 = any(&v54);
						if v55 {
							v63 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v54);
							v69 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v54);
							v75 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v54);
							v76 = i61e96849dfee7ae7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v54, a3, a4, a2, v63);
							v83 = add64(a0, cat_w(add_r(v75, mul_r(splat(4u32 as u32), and_r(and_r(v76, sub_r(v69, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
							v85 = { let a = l64(v83); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v54); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v91 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v54);
							sta_u32(add64(a0, cat_w(add_r(v91, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v54, v85);
							break 'b10;
						} else {
							break 'b10;
						}
					}
					if v40 {
						v101 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34) = (v39, v101);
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
		i10156dd678605f5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1, a2, v18, a4);
		return ;
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if64bc9b1407db3af(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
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
		v5 = i1d0926b5b515905f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla(cx.fp as u64 + 6400, 80);
			if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla(cx.fp as u64 + 18432, 80);
			cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v8, 80);
			v15 = i216721c8296e93f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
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

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6abcc122fd716e3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i595d71a4c5476e07(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6baea0647d1fe76(cx: Cx) {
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
	idd3e8aa1c24dc863(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6be22923ba0c459(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: u32, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla(cx.fp as u64 + 9728, 280);
	cpy(at((cx.fp as u64 + 9728), iota(0), 280), [(a0 as u64); 8], &v0, 176);
	v16 = fla(cx.fp as u64 + 9904, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64 + 9904)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 9912, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 9912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 9920, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64 + 9920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 9928, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 9928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	cpy(at((cx.fp as u64 + 9728).wrapping_add(208u64), iota(0), 280), [(a5 as u64); 8], &v0, 48);
	v26 = fla(cx.fp as u64 + 9984, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 9988, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64 + 9988)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 9992, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64 + 9992)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 9996, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64 + 9996)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10000, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64 + 10000)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 10004, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64 + 10004)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 18944, 280);
	cpy(at((cx.fp as u64 + 18944), iota(0), 280), at((cx.fp as u64 + 9728), iota(0), 280), &v0, 280);
	return ;
}

