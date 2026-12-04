//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `replaced_one`, called.
pub(super) unsafe fn i4a8e7881c0ba78eb(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<2>, a4: u32, a5: u32, a6: R<4>, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v93: R<4>;
	let mut v97: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v192: bool;
	let mut v188: R<2>;
	let mut v236: R<4>;
	let mut v240: R<4>;
	let mut v106: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v108: R<2>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v250: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v218: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v142: bool;
	let mut v138: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v279: R<4>;
	let mut v280: u64;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: u64;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v300: R<4>;
	let mut v304: R<4>;
	let mut v382: bool;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v293: R<2>;
	let mut v170: R<2>;
	let mut v313: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v402: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v455: bool;
	let mut v451: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v413: bool;
	let mut v409: R<2>;
	let mut v445: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v475: R<2>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<4>;
	let mut v344: bool;
	let mut v340: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<4>;
	let mut v483: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v441: R<2>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<4>;
	let mut v372: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a6)[first(&v2)] as u64);
		v29 = eq64(a6, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a2, splat64(600u64 as u64));
			v35 = lda_u64(v34, v2);
			v37 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 2]));
			v41 = lda_u32(add64(a2, add64(v35, v37)), v2);
			v43 = ceq_r(v41, splat((0i64 as i32) as u32));
			v44 = and_r(v2, v43);
			v45 = bic_r(v2, v44);
			v46 = any(&v45);
			if v46 {
				'b10: {
					v52 = lda_u64(v34, v45);
					v56 = lda_u32(add64(a2, add64(v52, v37)), v45);
					v58 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v56.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v59 = and_r(v45, v58);
					v60 = any(&v59);
					if v60 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v60 {
										'b26: {
											v78 = fla(cx.fp as u64 + 7680, 352);
											v79 = fla(cx.fp as u64 + 18944, 352);
											v80 = (l64(a0)[first(&v59)] as u64);
											v82 = eq64(a0, splat64(v80 as u64));
											v83 = bic_r(v59, v82);
											v84 = (l64(a2)[first(&v59)] as u64);
											v86 = eq64(a2, splat64(v84 as u64));
											v87 = bic_r(v59, v86);
											v88 = orr_r(v83, v87);
											v89 = any(&v88);
											if v89 {
												ibcfb186f8762bf36(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v93 = fla(cx.fp as u64 + 60928, 352);
												cpy(at((cx.fp as u64 + 18944), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v59, 352);
												break 'b26;
											} else {
												ic49f327f2c806086(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v80, splat(a1 as u32), v84, a3, splat(a5 as u32));
												v97 = fla(cx.fp as u64 + 60928, 352);
												cpy(at((cx.fp as u64 + 18944), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v59, 352);
												break 'b26;
											}
										}
										cpy(at((cx.fp as u64 + 7680), iota(0), 352), at((cx.fp as u64 + 18944), iota(0), 352), &v59, 352);
										v101 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v78);
										(v103, v104, v105) = (v59, v101, splat(0u32 as u32));
										'l31: loop {
											'b43: {
												v106 = any(&v103);
												if v106 {
													v114 = cne_r(v104, splat(4294967295u32 as u32));
													v115 = and_r(v103, v114);
													v116 = any(&v115);
													if v116 {
														'b55: {
															v119 = i45e2f1c3854f270a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v115, a0, a1, v104, a2, a3, a5);
															v120 = v119;
															v121 = and_r(v115, v120);
															v122 = any(&v121);
															if v122 {
																'b61: {
																	v126 = ne64(a6, splat64(0u64 as u64));
																	v127 = and_r(v121, v126);
																	v128 = any(&v127);
																	if v128 {
																		(v140, v141) = (v127, splat(0u32 as u32));
																		'l60: loop {
																			'b73: {
																				v142 = any(&v140);
																				if v142 {
																					v157 = clt_r(v141, splat(a4 as u32));
																					v158 = and_r(v140, v157);
																					v159 = any(&v158);
																					if v159 {
																						v162 = add_r(a7, v105);
																						v163 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a0, splat(a1 as u32), v104, v141);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a6, v162, v141, v163);
																						v165 = bic_r(v158, v44);
																						v166 = any(&v165);
																						if v166 {
																							v170 = bsl_r(v165, add_r(v141, splat(1u32 as u32)), v141);
																							(v140, v141) = (v165, v170);
																							continue 'l60;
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
																			v144 = bic_r(v127, v44);
																			v145 = add_r(a7, v105);
																			v147 = lda_u64(add64(a6, splat64(600u64 as u64)), v144);
																			sta_u32(add64(a6, add64(v147, cat_w(mul_r(splat(4u32 as u32), v145), R([vdupq_n_u32(0); 2])))), v144, splat((-1i64 as i32) as u32));
																			i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v144, a6, v145, splat((-1i64 as i32) as u32));
																			break 'b61;
																		}
																	} else {
																		break 'b61;
																	}
																}
																v138 = bsl_r(v121, add_r(v105, splat(1u32 as u32)), v105);
																v131 = v138;
																break 'b55;
															} else {
																v131 = v105;
																break 'b55;
															}
														}
														v132 = bic_r(v115, v44);
														v133 = any(&v132);
														if v133 {
															v173 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v132, v78);
															v174 = bsl_r(v132, v173, v104);
															(v103, v104, v105) = (v132, v174, v131);
															continue 'l31;
														} else {
															v108 = v131;
															break 'b43;
														}
													} else {
														v108 = v105;
														break 'b43;
													}
												} else {
													v108 = v105;
													break 'b43;
												}
											}
											v109 = bic_r(v59, v44);
											v110 = bsl_r(v109, v108, splat(0u32 as u32));
											v111 = orr_r(v44, v109);
											(v66, v67) = (v111, v110);
											break 'b10;
										}
									} else {
										(v66, v67) = (v44, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v71 = orr_r(v44, v59);
						(v66, v67) = (v71, splat(0u32 as u32));
						break 'b10;
					} else {
						(v66, v67) = (v44, splat(0u32 as u32));
						break 'b10;
					}
				}
				v68 = bic_r(v45, v66);
				v69 = any(&v68);
				if v69 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v181 = ne64(a6, splat64(0u64 as u64));
							v182 = and_r(v68, v181);
							v183 = any(&v182);
							if v183 {
								(v190, v191) = (v182, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v192 = any(&v190);
										if v192 {
											v206 = clt_r(v191, splat(a4 as u32));
											v207 = and_r(v190, v206);
											v208 = any(&v207);
											if v208 {
												v211 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v191);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, a7, v191, v211);
												v213 = bic_r(v207, v66);
												v214 = any(&v213);
												if v214 {
													v218 = bsl_r(v213, add_r(v191, splat(1u32 as u32)), v191);
													(v190, v191) = (v213, v218);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v194 = bic_r(v182, v66);
									v196 = lda_u64(add64(a6, splat64(600u64 as u64)), v194);
									sta_u32(add64(a6, add64(v196, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 2])))), v194, splat((1i64 as i32) as u32));
									i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v194, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v188 = bsl_r(v68, splat(1u32 as u32), v67);
						v50 = v188;
						break 'b5;
					} else {
						if v69 {
							'b34: {
								v221 = fla(cx.fp as u64 + 7424, 352);
								v222 = fla(cx.fp as u64 + 18688, 352);
								v223 = (l64(a0)[first(&v68)] as u64);
								v225 = eq64(a0, splat64(v223 as u64));
								v226 = bic_r(v68, v225);
								v227 = (l64(a2)[first(&v68)] as u64);
								v229 = eq64(a2, splat64(v227 as u64));
								v230 = bic_r(v68, v229);
								v231 = orr_r(v226, v230);
								v232 = any(&v231);
								if v232 {
									ibcfb186f8762bf36(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v236 = fla(cx.fp as u64 + 60928, 352);
									cpy(at((cx.fp as u64 + 18688), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v68, 352);
									break 'b34;
								} else {
									ic49f327f2c806086(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v223, splat(a1 as u32), v227, a3, splat(a5 as u32));
									v240 = fla(cx.fp as u64 + 60928, 352);
									cpy(at((cx.fp as u64 + 18688), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v68, 352);
									break 'b34;
								}
							}
							cpy(at((cx.fp as u64 + 7424), iota(0), 352), at((cx.fp as u64 + 18688), iota(0), 352), &v68, 352);
							v244 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v221);
							(v246, v247, v248, v249) = (v68, v244, v67, v66);
							'l40: loop {
								'b52: {
									v250 = any(&v246);
									if v250 {
										v258 = cne_r(v247, splat(4294967295u32 as u32));
										v259 = and_r(v246, v258);
										v260 = any(&v259);
										if v260 {
											v263 = i45e2f1c3854f270a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v259, a0, a1, v247, a2, a3, a4);
											v264 = v263;
											v265 = and_r(v259, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), v248);
											v267 = orr_r(v249, v265);
											v268 = bic_r(v259, v267);
											v269 = any(&v268);
											if v269 {
												v272 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v268, v221);
												v273 = bsl_r(v268, v272, v247);
												(v246, v247, v248, v249) = (v268, v273, v266, v267);
												continue 'l40;
											} else {
												(v252, v253) = (v267, v266);
												break 'b52;
											}
										} else {
											(v252, v253) = (v249, v248);
											break 'b52;
										}
									} else {
										(v252, v253) = (v249, v248);
										break 'b52;
									}
								}
								v254 = bic_r(v68, v252);
								v255 = any(&v254);
								if v255 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v279 = fla(cx.fp as u64 + 30208, 352);
												v280 = (l64(a0)[first(&v254)] as u64);
												v282 = eq64(a0, splat64(v280 as u64));
												v283 = bic_r(v254, v282);
												v284 = (l64(a2)[first(&v254)] as u64);
												v286 = eq64(a2, splat64(v284 as u64));
												v287 = bic_r(v254, v286);
												v288 = orr_r(v283, v287);
												v289 = any(&v288);
												if v289 {
													ibcfb186f8762bf36(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v300 = fla(cx.fp as u64 + 60928, 352);
													cpy(at((cx.fp as u64 + 30208), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v254, 352);
													break 'b74;
												} else {
													ic49f327f2c806086(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v280, splat(a1 as u32), v284, a3, splat(a5 as u32));
													v304 = fla(cx.fp as u64 + 60928, 352);
													cpy(at((cx.fp as u64 + 30208), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v254, 352);
													break 'b74;
												}
											}
											cpy(at((cx.fp as u64 + 7424), iota(0), 352), at((cx.fp as u64 + 30208), iota(0), 352), &v254, 352);
											v308 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v221);
											(v310, v311, v312) = (v254, v308, splat(0u32 as u32));
											'l79: loop {
												v313 = any(&v310);
												if v313 {
													v316 = cne_r(v311, splat(4294967295u32 as u32));
													v317 = and_r(v310, v316);
													v318 = any(&v317);
													if v318 {
														'b106: {
															v321 = i45e2f1c3854f270a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v317, a0, a1, v311, a2, a3, a5);
															v322 = v321;
															v323 = and_r(v317, v322);
															v324 = any(&v323);
															if v324 {
																'b113: {
																	v328 = ne64(a6, splat64(0u64 as u64));
																	v329 = and_r(v323, v328);
																	v330 = any(&v329);
																	if v330 {
																		(v342, v343) = (v329, splat(0u32 as u32));
																		'l112: loop {
																			'b127: {
																				v344 = any(&v342);
																				if v344 {
																					v359 = clt_r(v343, splat(a4 as u32));
																					v360 = and_r(v342, v359);
																					v361 = any(&v360);
																					if v361 {
																						v364 = add_r(a7, v312);
																						v365 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a0, splat(a1 as u32), v311, v343);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a6, v364, v343, v365);
																						v367 = bic_r(v360, v252);
																						v368 = any(&v367);
																						if v368 {
																							v372 = bsl_r(v367, add_r(v343, splat(1u32 as u32)), v343);
																							(v342, v343) = (v367, v372);
																							continue 'l112;
																						} else {
																							break 'b127;
																						}
																					} else {
																						break 'b127;
																					}
																				} else {
																					break 'b127;
																				}
																			}
																			v346 = bic_r(v329, v252);
																			v347 = add_r(a7, v312);
																			v349 = lda_u64(add64(a6, splat64(600u64 as u64)), v346);
																			sta_u32(add64(a6, add64(v349, cat_w(mul_r(splat(4u32 as u32), v347), R([vdupq_n_u32(0); 2])))), v346, splat((-1i64 as i32) as u32));
																			i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v346, a6, v347, splat((-1i64 as i32) as u32));
																			break 'b113;
																		}
																	} else {
																		break 'b113;
																	}
																}
																v340 = bsl_r(v323, add_r(v312, splat(1u32 as u32)), v312);
																v333 = v340;
																break 'b106;
															} else {
																v333 = v312;
																break 'b106;
															}
														}
														v334 = bic_r(v317, v252);
														v335 = any(&v334);
														if v335 {
															v375 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v334, v221);
															v376 = bsl_r(v334, v375, v311);
															(v310, v311, v312) = (v334, v376, v333);
															continue 'l79;
														} else {
															v293 = v333;
															break 'b82;
														}
													} else {
														v293 = v312;
														break 'b82;
													}
												} else {
													v293 = v312;
													break 'b82;
												}
											}
										} else {
											v291 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32));
											(v379, v380, v381) = (v254, splat(0u32 as u32), splat(0u32 as u32));
											'l70: loop {
												v382 = any(&v379);
												if v382 {
													v385 = clt_r(v380, v291);
													v386 = and_r(v379, v385);
													v387 = any(&v386);
													if v387 {
														'b93: {
															v390 = i65488fb4efaa1e31(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v386, a0, splat(a1 as u32), v380);
															v391 = v390;
															v392 = and_r(v386, v391);
															v393 = any(&v392);
															if v393 {
																'b99: {
																	v397 = ne64(a6, splat64(0u64 as u64));
																	v398 = and_r(v392, v397);
																	v399 = any(&v398);
																	if v399 {
																		(v411, v412) = (v398, splat(0u32 as u32));
																		'l98: loop {
																			'b118: {
																				v413 = any(&v411);
																				if v413 {
																					v428 = clt_r(v412, splat(a4 as u32));
																					v429 = and_r(v411, v428);
																					v430 = any(&v429);
																					if v430 {
																						v433 = add_r(a7, v381);
																						v434 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a0, splat(a1 as u32), v380, v412);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a6, v433, v412, v434);
																						v436 = bic_r(v429, v252);
																						v437 = any(&v436);
																						if v437 {
																							v441 = bsl_r(v436, add_r(v412, splat(1u32 as u32)), v412);
																							(v411, v412) = (v436, v441);
																							continue 'l98;
																						} else {
																							break 'b118;
																						}
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			}
																			v415 = bic_r(v398, v252);
																			v416 = add_r(a7, v381);
																			v418 = lda_u64(add64(a6, splat64(600u64 as u64)), v415);
																			sta_u32(add64(a6, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 2])))), v415, splat((-1i64 as i32) as u32));
																			i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v415, a6, v416, splat((-1i64 as i32) as u32));
																			break 'b99;
																		}
																	} else {
																		break 'b99;
																	}
																}
																v409 = bsl_r(v392, add_r(v381, splat(1u32 as u32)), v381);
																v402 = v409;
																break 'b93;
															} else {
																v402 = v381;
																break 'b93;
															}
														}
														v403 = bic_r(v386, v252);
														v404 = any(&v403);
														if v404 {
															v445 = bsl_r(v403, add_r(v380, splat(1u32 as u32)), v380);
															(v379, v380, v381) = (v403, v445, v402);
															continue 'l70;
														} else {
															v293 = v402;
															break 'b82;
														}
													} else {
														v293 = v381;
														break 'b82;
													}
												} else {
													v293 = v381;
													break 'b82;
												}
											}
										}
									}
									'b95: {
										v295 = ne64(a6, splat64(0u64 as u64));
										v296 = and_r(v254, v295);
										v297 = any(&v296);
										if v297 {
											(v453, v454) = (v296, splat(0u32 as u32));
											'l94: loop {
												'b111: {
													v455 = any(&v453);
													if v455 {
														v470 = clt_r(v454, splat(a4 as u32));
														v471 = and_r(v453, v470);
														v472 = any(&v471);
														if v472 {
															v475 = add_r(a7, v293);
															v476 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a2, a3, v454);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a6, v475, v454, v476);
															v478 = bic_r(v471, v252);
															v479 = any(&v478);
															if v479 {
																v483 = bsl_r(v478, add_r(v454, splat(1u32 as u32)), v454);
																(v453, v454) = (v478, v483);
																continue 'l94;
															} else {
																break 'b111;
															}
														} else {
															break 'b111;
														}
													} else {
														break 'b111;
													}
												}
												v457 = bic_r(v296, v252);
												v458 = add_r(a7, v293);
												v460 = lda_u64(add64(a6, splat64(600u64 as u64)), v457);
												sta_u32(add64(a6, add64(v460, cat_w(mul_r(splat(4u32 as u32), v458), R([vdupq_n_u32(0); 2])))), v457, splat((1i64 as i32) as u32));
												i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v457, a6, v458, splat((1i64 as i32) as u32));
												break 'b95;
											}
										} else {
											break 'b95;
										}
									}
									v451 = bsl_r(v254, add_r(v293, splat(1u32 as u32)), v253);
									v50 = v451;
									break 'b5;
								} else {
									v50 = v253;
									break 'b5;
								}
							}
						} else {
							v50 = v67;
							break 'b5;
						}
					}
				} else {
					v50 = v67;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i23eda49a6baadf17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, v27, a7);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `clif_f16_parent_step`, called.
pub(super) unsafe fn i4a977d56376a2e19(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = icc249ce77be785ca(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `house_hash_items_inner`, called.
pub(super) unsafe fn i4ad7107db7f9ee09(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i6c0a227ca58686f5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `consolidate_stats`'s chunk of every lane.
pub(super) unsafe fn i4b146c093ff1528c(cx: Cx) {
	let mut v9: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v55: i64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v104: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v149: R<2>;
	let mut v146: u32;
	let mut v147: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v150: bool;
	let mut v158: R<2>;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v166: u32;
	let mut v160: i32;
	let mut v162: R<2>;
	let mut v190: R<4>;
	let mut v194: R<4>;
	let mut v198: u32;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v202: u32;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: u64;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v230: R<4>;
	let mut v231: u64;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v239: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v269: R<4>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v256: R<4>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v301: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: i64;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v328: bool;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v384: R<4>;
	let mut v385: u32;
	let mut v386: R<4>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v353: R<4>;
	let mut v387: R<2>;
	let mut v388: u32;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v403: R<4>;
	let mut v404: u32;
	let mut v354: bool;
	let mut v408: bool;
	let mut v357: R<2>;
	let mut v359: R<4>;
	let mut v361: R<4>;
	let mut v364: R<4>;
	let mut v415: R<4>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v478: R<4>;
	let mut v479: u32;
	let mut v480: R<4>;
	let mut v419: R<2>;
	let mut v422: R<4>;
	let mut v425: R<2>;
	let mut v428: R<4>;
	let mut v381: R<2>;
	let mut v481: R<2>;
	let mut v482: u32;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v488: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<4>;
	let mut v498: u32;
	let mut v436: u32;
	let mut v438: u64;
	let mut v440: u32;
	let mut v442: u64;
	let mut v445: u64;
	let mut v446: u32;
	let mut v465: u64;
	let mut v508: R<4>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v447: u32;
	let mut v452: u32;
	let mut v454: u64;
	let mut v458: u32;
	let mut v460: u64;
	let mut v461: i64;
	let mut v509: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v515: R<2>;
	let mut v518: R<4>;
	let mut v521: R<2>;
	let mut v524: R<4>;
	let mut v470: u64;
	let mut v574: R<4>;
	let mut v575: R<4>;
	let mut v576: R<2>;
	let mut v577: u32;
	let mut v582: R<4>;
	let mut v583: R<2>;
	let mut v532: u32;
	let mut v534: u64;
	let mut v536: u32;
	let mut v538: u64;
	let mut v471: u32;
	let mut v541: u64;
	let mut v542: u32;
	let mut v561: u64;
	let mut v543: u32;
	let mut v548: u32;
	let mut v550: u64;
	let mut v554: u32;
	let mut v556: u64;
	let mut v557: i64;
	let mut v566: u64;
	let mut v567: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v44 = 0u32;
		v55 = 0i64;
		v58 = 0u64;
		v61 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v67 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v71 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v67 >= v71)) {
				return;
			} else {
				v76 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v81 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v76 >= v81)) {
					return;
				} else {
					v85 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v90 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v85 >= v90)) {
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
	v95 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v96 = iota(cx.lid0);
	v97 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v98 = (cx.fp as u64 + 16896);
	v99 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v101 = (cx.fp as u64 + 79872);
	{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v99 as u64) as *mut u8, 176); }
	{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v98 as u64) as *mut u8, 176); }
	v104 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v15, v13, v95);
	if ((v104 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v108 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v15, v13, v104);
			v112 = v11.wrapping_add((((v104.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v115 = v12.wrapping_add(((v104.wrapping_mul(v63) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = v14.wrapping_add(v121);
			v123 = v15.wrapping_add(v121);
			v124 = v95.wrapping_sub(v108);
			v126 = ceq_r(v96, splat(0u32 as u32));
			v127 = any(&v126);
			if v127 {
				'b17: {
					v129 = v42.wrapping_add(0u64);
					v134 = (((v122.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v135 = (v124 >= v134);
					if v135 {
						v149 = splat(if v135 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v146 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v147 = (v146 != 0u32);
							if v147 {
								v158 = splat(if v147 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v154 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v156 = bsl_r(v126, splat(if ((v154 != 0u32)) { u32::MAX } else { 0 }), splat(if v147 { u32::MAX } else { 0 }));
								v158 = v156;
								break 'b24;
							}
						}
						v160 = (words2(and_r(v158, splat(1)))[first(&v126)] as i32);
						v162 = bsl_r(v126, splat(if ((v160 != 0)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v149 = v162;
						break 'b17;
					}
				}
				'b27: {
					v150 = (words2(v149)[first(&v126)] != 0);
					if v150 {
						v166 = 1u32;
						break 'b27;
					} else {
						v166 = 0u32;
						break 'b27;
					}
				}
				(((v129 as u64)) as *mut u32).write_unaligned(v166);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v140 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v141 = (v140 != 0u32);
		if v141 {
			return;
		} else {
			'b28: {
				v170 = fla(cx.fp as u64 + 29184, 208);
				v171 = fla(cx.fp as u64 + 35840, 208);
				i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, v112, v115, true);
				v173 = fla(cx.fp as u64 + 82432, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 82432), iota(0), 208), &v9, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v9, 208);
				v176 = fla(cx.fp as u64 + 42496, 64);
				v177 = v112.wrapping_add(4u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v178 as u32));
				v180 = fla(cx.fp as u64 + 29388, 208);
				v181 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v182 = fla(cx.fp as u64 + 44544, 64);
				v183 = (l64(v179)[first(&v9)] as u64);
				v185 = eq64(v179, splat64(v183 as u64));
				v186 = bic_r(v9, v185);
				v187 = any(&v186);
				if v187 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v179, v181);
					v190 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v183, v181);
					v194 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v9, 64);
				v198 = (((v177 as u64)) as *const u32).read_unaligned();
				v199 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v198 as u32));
				v200 = fla(cx.fp as u64 + 46848, 104);
				v202 = (((v112.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v203 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v202 as u32));
				v204 = fla(cx.fp as u64 + 62976, 64);
				cpy(at((cx.fp as u64 + 62976), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
				v206 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v208 = lda_u32(add64(v206, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v209 = fla(cx.fp as u64 + 50176, 104);
				v210 = (l64(v203)[first(&v9)] as u64);
				v212 = eq64(v203, splat64(v210 as u64));
				v213 = bic_r(v9, v212);
				v214 = (l64(v170)[first(&v9)] as u64);
				v216 = eq64(v170, splat64(v214 as u64));
				v217 = bic_r(v9, v216);
				v218 = orr_r(v213, v217);
				v219 = any(&v218);
				if v219 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v203, v170, v208);
					v222 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v210, v214, v208);
					v226 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v9, 104);
				v230 = fla(cx.fp as u64 + 53504, 280);
				v231 = (l64(v199)[first(&v9)] as u64);
				v233 = eq64(v199, splat64(v231 as u64));
				v234 = bic_r(v9, v233);
				v235 = orr_r(v217, v234);
				v236 = any(&v235);
				if v236 {
					ib9b54018cac93615(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v170, v199);
					v239 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v9, 280);
					break 'b34;
				} else {
					i7183185c940c67b0(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v214, v231);
					v243 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v9, 280);
					break 'b34;
				}
			}
			v246 = fla(cx.fp as u64 + 63232, 104);
			cpy(at((cx.fp as u64 + 63232), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v9, 104);
			v248 = fla(cx.fp as u64 + 66560, 280);
			cpy(at((cx.fp as u64 + 66560), iota(0), 280), at((cx.fp as u64 + 53504), iota(0), 280), &v9, 280);
			(v251, v252, v253) = (v9, splat(v124 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v254 = any(&v251);
					if v254 {
						v269 = add64(v248, splat64(12u64 as u64));
						v271 = mul64(cat_w(v253, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v272 = add64(v269, v271);
						v273 = lda_u32(v272, v251);
						v275 = add64(add64(v248, splat64(24u64 as u64)), v271);
						v276 = lda_u32(v275, v251);
						v279 = cge_r(v252, mul_r(v273, v276));
						v280 = and_r(v251, v279);
						v281 = any(&v280);
						if v281 {
							v284 = lda_u32(v272, v280);
							v285 = lda_u32(v275, v280);
							v288 = bsl_r(v280, sub_r(v252, mul_r(v284, v285)), v252);
							v290 = bsl_r(v280, add_r(v253, splat(1u32 as u32)), v253);
							(v251, v252, v253) = (v280, v288, v290);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v256 = add64(v248, splat64(24u64 as u64));
					v258 = mul64(cat_w(v253, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v259 = add64(v256, v258);
					v260 = lda_u32(v259, R([vdupq_n_u32(u32::MAX); 2]));
					v261 = { let w0 = words2(v252); let w1 = words2(v260); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v262 = lda_u32(v259, R([vdupq_n_u32(u32::MAX); 2]));
					v263 = { let w0 = words2(v252); let w1 = words2(v262); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v265 = ceq_r(v253, splat(0u32 as u32));
					v266 = bic_r(v9, v265);
					v267 = any(&v265);
					if v267 {
						v294 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v265, add64(v248, splat64(40u64 as u64)));
						v297 = v294;
						break 'b43;
					} else {
						v297 = splat(v44 as u32);
						break 'b43;
					}
				}
				'b46: {
					v298 = any(&v266);
					if v298 {
						v301 = lda_u32(add64(v248, v258), v266);
						v306 = lda_u32(add64(v199, cat_w(add_r(add_r(v301, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
						v307 = bsl_r(v266, v306, v297);
						v310 = v307;
						break 'b46;
					} else {
						v310 = v297;
						break 'b46;
					}
				}
				v312 = mul_r(add_r(v263, splat(1u32 as u32)), splat(1024u32 as u32));
				v314 = clt_r(v312, v310);
				v315 = bic_r(v9, v314);
				v316 = bsl_r(v315, v310, v312);
				v317 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v319 = add_r(mul_r(v263, splat(1024u32 as u32)), v96);
				(v321, v322, v323, v324, v325, v326, v327) = (v9, v319, splat64(v55 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v55 as u64), splat64(v317 as u64), splat64(v55 as u64));
				'l47: loop {
					'b52: {
						v328 = any(&v321);
						if v328 {
							v338 = clt_r(v322, v316);
							v339 = and_r(v321, v338);
							v340 = any(&v339);
							if v340 {
								'b56: {
									v343 = and_r(v339, v265);
									v344 = bic_r(v339, v265);
									v345 = any(&v343);
									if v345 {
										v349 = i56356857df66b26e(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v343, add64(v248, splat64(40u64 as u64)), v322, v261);
										v350 = bsl_w(v343, v349, v323);
										v353 = v350;
										break 'b56;
									} else {
										v353 = v323;
										break 'b56;
									}
								}
								'b63: {
									v354 = any(&v344);
									if v354 {
										v357 = lda_u32(add64(v248, v258), v344);
										v359 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v344, v199, add_r(v357, splat(40u32 as u32)), v322, v261);
										v361 = bsl_w(v344, v359, v353);
										v364 = v361;
										break 'b63;
									} else {
										v364 = v353;
										break 'b63;
									}
								}
								v366 = lt64s(v364, v324);
								v367 = and_r(v339, v366);
								v368 = bic_r(v339, v366);
								v370 = bsl_w(v368, v324, bsl_w(v367, v364, v325));
								v371 = bsl_w(v339, v370, v324);
								v373 = lt64s(v326, v364);
								v374 = and_r(v339, v373);
								v375 = bic_r(v339, v373);
								v377 = bsl_w(v375, v326, bsl_w(v374, v364, v327));
								v378 = bsl_w(v339, v377, v326);
								if v340 {
									v381 = bsl_r(v339, add_r(v322, splat(v97 as u32)), v322);
									(v321, v322, v323, v324, v325, v326, v327) = (v339, v381, v364, v371, v370, v378, v377);
									continue 'l47;
								} else {
									(v330, v331) = (v371, v378);
									break 'b52;
								}
							} else {
								(v330, v331) = (v324, v326);
								break 'b52;
							}
						} else {
							(v330, v331) = (v324, v326);
							break 'b52;
						}
					}
					v332 = v330;
					v333 = and_r(v96, splat(7));
					v334 = R(core::array::from_fn(|r| vshlq_u32(v96.0[r], vdupq_n_s32(-3))));
					v335 = v97.checked_div(8u32).unwrap_or(0);
					(v384, v385, v386) = (v332, 1u32, splat64(v58 as u64));
					'l55: loop {
						v387 = lo::<2, 4>(v384);
						v388 = (v385 & 7u32);
						v389 = { let v = words2(v387); let l = words2(splat(v388 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v392 = { let v = words2((lo::<2, 4>(shr64(v384, (32u64 as u32) % 64)))); let l = words2(splat(v388 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v394 = shl64(cat_w(v392, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
						v396 = orr_r(v394, cat_w(v389, R([vdupq_n_u32(0); 2])));
						v397 = v384;
						v400 = lt64s(v397, v396);
						v401 = bic_r(v9, v400);
						v403 = bsl_w(v401, v396, bsl_w(v400, v384, v386));
						v404 = v385.wrapping_shl(1u32 as u32);
						if ((v404 < 8u32)) {
							(v384, v385, v386) = (v403, v404, v403);
							continue 'l55;
						} else {
							'b64: {
								v408 = (v335 <= 1u32);
								if v408 {
									v415 = v403;
									break 'b64;
								} else {
									'b70: {
										v412 = ceq_r(v333, splat(0u32 as u32));
										v413 = any(&v412);
										if v413 {
											v419 = mul_r(splat(2u32 as u32), v334);
											v422 = add64(splat64(v43 as u64), mul64(cat_w(v419, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v419); stj_u32(v412, (lo::<2, 4>(v403)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v425 = add_r(v419, splat(1u32 as u32));
											v428 = add64(splat64(v43 as u64), mul64(cat_w(v425, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v425); stj_u32(v412, (lo::<2, 4>(shr64(v403, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v436 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v438 = ((v436 as u64)).wrapping_shl(32u64 as u32);
										v440 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v442 = (v438 | ((v440 as u64)));
										if ((1u32 < v335)) {
											(v445, v446) = (v442, 1u32);
											'l77: loop {
												'b87: {
													v447 = 2u32.wrapping_mul(v446);
													v452 = (((v43.wrapping_add((((v447.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v454 = ((v452 as u64)).wrapping_shl(32u64 as u32);
													v458 = (((v43.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v460 = (v454 | ((v458 as u64)));
													v461 = (v445 as i64);
													if ((v461 < ((v460 as i64)))) {
														v470 = v445;
														break 'b87;
													} else {
														v470 = v460;
														break 'b87;
													}
												}
												v471 = v446.wrapping_add(1u32);
												if ((v471 < v335)) {
													(v445, v446) = (v470, v471);
													continue 'l77;
												} else {
													v465 = v470;
													break 'b78;
												}
											}
										} else {
											v465 = v442;
											break 'b78;
										}
									}
									v415 = splat64(v465 as u64);
									break 'b64;
								}
							}
							v416 = v415;
							v417 = v331;
							(v478, v479, v480) = (v417, 1u32, splat64(v58 as u64));
							'l69: loop {
								v481 = lo::<2, 4>(v478);
								v482 = (v479 & 7u32);
								v483 = { let v = words2(v481); let l = words2(splat(v482 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v486 = { let v = words2((lo::<2, 4>(shr64(v478, (32u64 as u32) % 64)))); let l = words2(splat(v482 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v488 = shl64(cat_w(v486, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
								v490 = orr_r(v488, cat_w(v483, R([vdupq_n_u32(0); 2])));
								v491 = v478;
								v494 = lt64s(v491, v490);
								v495 = bic_r(v9, v494);
								v497 = bsl_w(v495, v478, bsl_w(v494, v490, v480));
								v498 = v479.wrapping_shl(1u32 as u32);
								if ((v498 < 8u32)) {
									(v478, v479, v480) = (v497, v498, v497);
									continue 'l69;
								} else {
									'b79: {
										if v408 {
											v508 = v497;
											break 'b79;
										} else {
											'b86: {
												v505 = ceq_r(v333, splat(0u32 as u32));
												v506 = any(&v505);
												if v506 {
													v515 = mul_r(splat(2u32 as u32), v334);
													v518 = add64(splat64(v43 as u64), mul64(cat_w(v515, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v515); stj_u32(v505, (lo::<2, 4>(v497)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v521 = add_r(v515, splat(1u32 as u32));
													v524 = add64(splat64(v43 as u64), mul64(cat_w(v521, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v521); stj_u32(v505, (lo::<2, 4>(shr64(v497, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v532 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v534 = ((v532 as u64)).wrapping_shl(32u64 as u32);
												v536 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v538 = (v534 | ((v536 as u64)));
												if ((1u32 < v335)) {
													(v541, v542) = (v538, 1u32);
													'l92: loop {
														'b96: {
															v543 = 2u32.wrapping_mul(v542);
															v548 = (((v43.wrapping_add((((v543.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v550 = ((v548 as u64)).wrapping_shl(32u64 as u32);
															v554 = (((v43.wrapping_add((((v543 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v556 = (v550 | ((v554 as u64)));
															v557 = (v541 as i64);
															if ((v557 < ((v556 as i64)))) {
																v566 = v556;
																break 'b96;
															} else {
																v566 = v541;
																break 'b96;
															}
														}
														v567 = v542.wrapping_add(1u32);
														if ((v567 < v335)) {
															(v541, v542) = (v566, v567);
															continue 'l92;
														} else {
															v561 = v566;
															break 'b93;
														}
													}
												} else {
													v561 = v538;
													break 'b93;
												}
											}
											v508 = splat64(v561 as u64);
											break 'b79;
										}
									}
									v509 = v508;
									v511 = cne_r(v96, splat(0u32 as u32));
									v512 = bic_r(v9, v511);
									v513 = any(&v512);
									if v513 {
										v574 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v575 = fla(cx.fp as u64 + 63248, 104);
										v576 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v577 = 16u32.wrapping_mul(v124);
										sta_u64(add64(v574, cat_w(add_r(v576, splat(v577 as u32)), R([vdupq_n_u32(0); 2]))), v512, v416);
										v582 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v583 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										sta_u64(add64(v582, cat_w(add_r(add_r(v583, splat(v577 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v512, v509);
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `merge_passes_items_inner`, called.
pub(super) unsafe fn i4b4bd69d6481eb37(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ib5ff7dbc9d01a2fd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `anti_rows_clear_items_inner`, called.
pub(super) unsafe fn i4b72634b4947f6fc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i945639937c777a8e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `runs_get`, called.
pub(super) unsafe fn i4b9a088fde59c692(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `delta_first`, called.
pub(super) unsafe fn i4bd5df363171e283(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v37: u32;
	'b3: {
		v4 = k;
		v11 = (l64(a1)[first(&v4)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a1, splat64(8u64 as u64)), v4);
			v25 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v18, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v26 = lda_u32(a1, v4);
			v31 = add64(add64(v25, mul64(cat_w(mul_r(v26, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(add64(v31, splat64((((a2 as u64)).wrapping_mul(4u64)) as u64)), v4);
			v39 = v35;
			break 'b3;
		} else {
			v37 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v11, a2);
			v39 = splat(v37 as u32);
			break 'b3;
		}
	}
	return v39;
}

/// `k0_pass_keep_items_inner`, called.
pub(super) unsafe fn i4bf6945ad4487085(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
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
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_header_inner`, called.
pub(super) unsafe fn i4bf6c0d5d53b34c1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v140: R<2>;
	let mut v148: u32;
	let mut v143: u32;
	let mut v150: u32;
	let mut v151: R<4>;
	let mut v152: u32;
	let mut v155: R<4>;
	let mut v156: u32;
	let mut v157: R<4>;
	let mut v161: R<2>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v192: u32;
	let mut v196: R<2>;
	let mut v178: u32;
	let mut v204: u32;
	let mut v199: u32;
	let mut v206: u32;
	let mut v207: R<4>;
	let mut v208: u32;
	let mut v211: R<4>;
	let mut v212: u32;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: R<4>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v228: u64;
	let mut v229: u64;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v248: u32;
	let mut v252: R<2>;
	let mut v234: u32;
	let mut v260: u32;
	let mut v255: u32;
	let mut v262: u32;
	let mut v263: R<4>;
	let mut v264: u32;
	let mut v267: R<4>;
	let mut v268: u32;
	let mut v269: R<4>;
	let mut v273: R<2>;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: R<4>;
	let mut v279: u64;
	let mut v280: u32;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v284: u64;
	let mut v285: u64;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v304: u32;
	let mut v308: R<2>;
	let mut v290: u32;
	let mut v316: u32;
	let mut v311: u32;
	let mut v318: u32;
	let mut v319: R<4>;
	let mut v320: u32;
	let mut v323: R<4>;
	let mut v324: u32;
	let mut v325: R<4>;
	let mut v329: R<2>;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: R<4>;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: R<4>;
	let mut v339: R<4>;
	let mut v340: u64;
	let mut v341: u64;
	let mut v354: u64;
	let mut v355: u32;
	let mut v356: R<4>;
	let mut v358: R<2>;
	let mut v360: u32;
	let mut v364: R<2>;
	let mut v346: u32;
	let mut v372: u32;
	let mut v367: u32;
	let mut v374: u32;
	let mut v375: R<4>;
	let mut v376: u32;
	let mut v379: R<4>;
	let mut v380: u32;
	let mut v381: R<4>;
	let mut v385: R<2>;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: R<4>;
	let mut v391: u64;
	let mut v392: u32;
	let mut v393: R<4>;
	let mut v395: R<4>;
	let mut v396: u64;
	let mut v397: u64;
	let mut v410: u64;
	let mut v411: u32;
	let mut v412: R<4>;
	let mut v414: R<2>;
	let mut v416: u32;
	let mut v420: R<2>;
	let mut v402: u32;
	let mut v428: u32;
	let mut v423: u32;
	let mut v430: u32;
	let mut v431: R<4>;
	let mut v432: u32;
	let mut v435: R<4>;
	let mut v436: u32;
	let mut v437: R<4>;
	let mut v441: R<2>;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v447: u64;
	let mut v448: u32;
	let mut v449: R<4>;
	let mut v451: R<4>;
	let mut v452: u64;
	let mut v453: u64;
	let mut v466: u64;
	let mut v467: u32;
	let mut v468: R<4>;
	let mut v470: R<2>;
	let mut v472: u32;
	let mut v476: R<2>;
	let mut v458: u32;
	let mut v484: u32;
	let mut v479: u32;
	let mut v486: u32;
	let mut v487: R<4>;
	let mut v488: u32;
	let mut v491: R<4>;
	let mut v492: u32;
	let mut v493: R<4>;
	let mut v497: R<2>;
	let mut v500: u64;
	let mut v501: u32;
	let mut v502: R<4>;
	let mut v503: u64;
	let mut v504: u32;
	let mut v505: R<4>;
	let mut v507: R<4>;
	let mut v508: u64;
	let mut v509: u64;
	let mut v522: u64;
	let mut v523: u32;
	let mut v524: R<4>;
	let mut v526: R<2>;
	let mut v528: u32;
	let mut v532: R<2>;
	let mut v514: u32;
	let mut v535: u32;
	let mut v537: u32;
	let mut v538: R<4>;
	let mut v539: u32;
	let mut v542: R<4>;
	let mut v543: u32;
	let mut v544: R<4>;
	let mut v548: R<2>;
	let mut v551: u64;
	let mut v552: u32;
	let mut v553: R<4>;
	let mut v554: u64;
	let mut v555: u32;
	let mut v556: R<4>;
	let mut v558: R<4>;
	let mut v559: u64;
	let mut v560: u64;
	let mut v565: u32;
	v11 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 37888);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v11, v99);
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
		v110 = and_r(v11, v109);
		v111 = bic_r(v11, v110);
		v112 = any(&v111);
		if v112 {
			'b15: {
				v123 = v81.wrapping_add(16u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v130 = v78.wrapping_add(0u64);
						v131 = (((v130 as u64)) as *const u32).read_unaligned();
						v132 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v131 as u32));
						v134 = lda_u32(add64(v132, splat64(324u64 as u64)), v111);
						v136 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v140 = add_r(v134, splat(128u32.wrapping_mul(v136.wrapping_mul(8u32).wrapping_add(0u32)) as u32));
						if v112 {
							v148 = 0u32;
							'l16: loop {
								v150 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v150 as u32));
								v152 = 4u32.wrapping_mul(v148);
								v155 = add64(v151, splat64(((344u32.wrapping_add(v152) as u64)) as u64));
								v156 = (((v130 as u64)) as *const u32).read_unaligned();
								v157 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v156 as u32));
								v161 = lda_u32(add64(v157, cat_w(add_r(v140, splat(v152 as u32)), R([vdupq_n_u32(0); 2]))), v111);
								sta_u32(v155, v111, v161);
								if v112 {
									v178 = v148.wrapping_add(1u32);
									if v112 {
										if ((v178 < 32u32)) {
											v148 = v178;
											continue 'l16;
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
						} else {
							break 'b17;
						}
					}
					v164 = v78.wrapping_add(8u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v165 as u32));
					v167 = (((v64 as u64)) as *const u64).read_unaligned();
					v168 = (((v164 as u64)) as *const u32).read_unaligned();
					v169 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v167, splat(v168 as u32));
					v171 = lda_u64(add64(v169, splat64(24u64 as u64)), v111);
					v172 = (l64(v166)[first(&v111)] as u64);
					v173 = (l64(v171)[first(&v111)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v172, v173);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v143 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v143.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v186 = v78.wrapping_add(0u64);
						v187 = (((v186 as u64)) as *const u32).read_unaligned();
						v188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v187 as u32));
						v190 = lda_u32(add64(v188, splat64(324u64 as u64)), v111);
						v192 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v196 = add_r(v190, splat(128u32.wrapping_mul(v192.wrapping_mul(8u32).wrapping_add(1u32)) as u32));
						if v112 {
							v204 = 0u32;
							'l27: loop {
								v206 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v207 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v206 as u32));
								v208 = 4u32.wrapping_mul(v204);
								v211 = add64(v207, splat64(((344u32.wrapping_add(v208) as u64)) as u64));
								v212 = (((v186 as u64)) as *const u32).read_unaligned();
								v213 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v212 as u32));
								v217 = lda_u32(add64(v213, cat_w(add_r(v196, splat(v208 as u32)), R([vdupq_n_u32(0); 2]))), v111);
								sta_u32(v211, v111, v217);
								if v112 {
									v234 = v204.wrapping_add(1u32);
									if v112 {
										if ((v234 < 32u32)) {
											v204 = v234;
											continue 'l27;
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
						} else {
							break 'b28;
						}
					}
					v220 = v78.wrapping_add(12u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v221 as u32));
					v223 = (((v64 as u64)) as *const u64).read_unaligned();
					v224 = (((v220 as u64)) as *const u32).read_unaligned();
					v225 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v223, splat(v224 as u32));
					v227 = lda_u64(add64(v225, splat64(24u64 as u64)), v111);
					v228 = (l64(v222)[first(&v111)] as u64);
					v229 = (l64(v227)[first(&v111)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v228, v229);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v242 = v78.wrapping_add(0u64);
						v243 = (((v242 as u64)) as *const u32).read_unaligned();
						v244 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v243 as u32));
						v246 = lda_u32(add64(v244, splat64(324u64 as u64)), v111);
						v248 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v252 = add_r(v246, splat(128u32.wrapping_mul(v248.wrapping_mul(8u32).wrapping_add(2u32)) as u32));
						if v112 {
							v260 = 0u32;
							'l40: loop {
								v262 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v263 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v262 as u32));
								v264 = 4u32.wrapping_mul(v260);
								v267 = add64(v263, splat64(((344u32.wrapping_add(v264) as u64)) as u64));
								v268 = (((v242 as u64)) as *const u32).read_unaligned();
								v269 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v268 as u32));
								v273 = lda_u32(add64(v269, cat_w(add_r(v252, splat(v264 as u32)), R([vdupq_n_u32(0); 2]))), v111);
								sta_u32(v267, v111, v273);
								if v112 {
									v290 = v260.wrapping_add(1u32);
									if v112 {
										if ((v290 < 32u32)) {
											v260 = v290;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v276 = v78.wrapping_add(16u64);
					v277 = (((v276 as u64)) as *const u32).read_unaligned();
					v278 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v277 as u32));
					v279 = (((v64 as u64)) as *const u64).read_unaligned();
					v280 = (((v276 as u64)) as *const u32).read_unaligned();
					v281 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v279, splat(v280 as u32));
					v283 = lda_u64(add64(v281, splat64(24u64 as u64)), v111);
					v284 = (l64(v278)[first(&v111)] as u64);
					v285 = (l64(v283)[first(&v111)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v284, v285);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v255 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v255.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v298 = v78.wrapping_add(0u64);
						v299 = (((v298 as u64)) as *const u32).read_unaligned();
						v300 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v299 as u32));
						v302 = lda_u32(add64(v300, splat64(324u64 as u64)), v111);
						v304 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v308 = add_r(v302, splat(128u32.wrapping_mul(v304.wrapping_mul(8u32).wrapping_add(3u32)) as u32));
						if v112 {
							v316 = 0u32;
							'l53: loop {
								v318 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v319 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v318 as u32));
								v320 = 4u32.wrapping_mul(v316);
								v323 = add64(v319, splat64(((344u32.wrapping_add(v320) as u64)) as u64));
								v324 = (((v298 as u64)) as *const u32).read_unaligned();
								v325 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v324 as u32));
								v329 = lda_u32(add64(v325, cat_w(add_r(v308, splat(v320 as u32)), R([vdupq_n_u32(0); 2]))), v111);
								sta_u32(v323, v111, v329);
								if v112 {
									v346 = v316.wrapping_add(1u32);
									if v112 {
										if ((v346 < 32u32)) {
											v316 = v346;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v332 = v78.wrapping_add(20u64);
					v333 = (((v332 as u64)) as *const u32).read_unaligned();
					v334 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v333 as u32));
					v335 = (((v64 as u64)) as *const u64).read_unaligned();
					v336 = (((v332 as u64)) as *const u32).read_unaligned();
					v337 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v335, splat(v336 as u32));
					v339 = lda_u64(add64(v337, splat64(24u64 as u64)), v111);
					v340 = (l64(v334)[first(&v111)] as u64);
					v341 = (l64(v339)[first(&v111)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v340, v341);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v311 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v311.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v354 = v78.wrapping_add(0u64);
						v355 = (((v354 as u64)) as *const u32).read_unaligned();
						v356 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v355 as u32));
						v358 = lda_u32(add64(v356, splat64(324u64 as u64)), v111);
						v360 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v364 = add_r(v358, splat(128u32.wrapping_mul(v360.wrapping_mul(8u32).wrapping_add(4u32)) as u32));
						if v112 {
							v372 = 0u32;
							'l66: loop {
								v374 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v375 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v374 as u32));
								v376 = 4u32.wrapping_mul(v372);
								v379 = add64(v375, splat64(((344u32.wrapping_add(v376) as u64)) as u64));
								v380 = (((v354 as u64)) as *const u32).read_unaligned();
								v381 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v380 as u32));
								v385 = lda_u32(add64(v381, cat_w(add_r(v364, splat(v376 as u32)), R([vdupq_n_u32(0); 2]))), v111);
								sta_u32(v379, v111, v385);
								if v112 {
									v402 = v372.wrapping_add(1u32);
									if v112 {
										if ((v402 < 32u32)) {
											v372 = v402;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v388 = v78.wrapping_add(24u64);
					v389 = (((v388 as u64)) as *const u32).read_unaligned();
					v390 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v389 as u32));
					v391 = (((v64 as u64)) as *const u64).read_unaligned();
					v392 = (((v388 as u64)) as *const u32).read_unaligned();
					v393 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v391, splat(v392 as u32));
					v395 = lda_u64(add64(v393, splat64(24u64 as u64)), v111);
					v396 = (l64(v390)[first(&v111)] as u64);
					v397 = (l64(v395)[first(&v111)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v396, v397);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v367 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v367.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v410 = v78.wrapping_add(0u64);
						v411 = (((v410 as u64)) as *const u32).read_unaligned();
						v412 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v411 as u32));
						v414 = lda_u32(add64(v412, splat64(324u64 as u64)), v111);
						v416 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v420 = add_r(v414, splat(128u32.wrapping_mul(v416.wrapping_mul(8u32).wrapping_add(5u32)) as u32));
						if v112 {
							v428 = 0u32;
							'l79: loop {
								v430 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v431 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v430 as u32));
								v432 = 4u32.wrapping_mul(v428);
								v435 = add64(v431, splat64(((344u32.wrapping_add(v432) as u64)) as u64));
								v436 = (((v410 as u64)) as *const u32).read_unaligned();
								v437 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v436 as u32));
								v441 = lda_u32(add64(v437, cat_w(add_r(v420, splat(v432 as u32)), R([vdupq_n_u32(0); 2]))), v111);
								sta_u32(v435, v111, v441);
								if v112 {
									v458 = v428.wrapping_add(1u32);
									if v112 {
										if ((v458 < 32u32)) {
											v428 = v458;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v444 = v78.wrapping_add(28u64);
					v445 = (((v444 as u64)) as *const u32).read_unaligned();
					v446 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v445 as u32));
					v447 = (((v64 as u64)) as *const u64).read_unaligned();
					v448 = (((v444 as u64)) as *const u32).read_unaligned();
					v449 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v447, splat(v448 as u32));
					v451 = lda_u64(add64(v449, splat64(24u64 as u64)), v111);
					v452 = (l64(v446)[first(&v111)] as u64);
					v453 = (l64(v451)[first(&v111)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v452, v453);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v423 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v423.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v466 = v78.wrapping_add(0u64);
						v467 = (((v466 as u64)) as *const u32).read_unaligned();
						v468 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v467 as u32));
						v470 = lda_u32(add64(v468, splat64(324u64 as u64)), v111);
						v472 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v476 = add_r(v470, splat(128u32.wrapping_mul(v472.wrapping_mul(8u32).wrapping_add(6u32)) as u32));
						if v112 {
							v484 = 0u32;
							'l92: loop {
								v486 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v487 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v486 as u32));
								v488 = 4u32.wrapping_mul(v484);
								v491 = add64(v487, splat64(((344u32.wrapping_add(v488) as u64)) as u64));
								v492 = (((v466 as u64)) as *const u32).read_unaligned();
								v493 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v492 as u32));
								v497 = lda_u32(add64(v493, cat_w(add_r(v476, splat(v488 as u32)), R([vdupq_n_u32(0); 2]))), v111);
								sta_u32(v491, v111, v497);
								if v112 {
									v514 = v484.wrapping_add(1u32);
									if v112 {
										if ((v514 < 32u32)) {
											v484 = v514;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v500 = v78.wrapping_add(32u64);
					v501 = (((v500 as u64)) as *const u32).read_unaligned();
					v502 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v501 as u32));
					v503 = (((v64 as u64)) as *const u64).read_unaligned();
					v504 = (((v500 as u64)) as *const u32).read_unaligned();
					v505 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v503, splat(v504 as u32));
					v507 = lda_u64(add64(v505, splat64(24u64 as u64)), v111);
					v508 = (l64(v502)[first(&v111)] as u64);
					v509 = (l64(v507)[first(&v111)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v508, v509);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v479 = (((v123 as u64)) as *const u32).read_unaligned();
			if ((((v479.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v522 = v78.wrapping_add(0u64);
					v523 = (((v522 as u64)) as *const u32).read_unaligned();
					v524 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v523 as u32));
					v526 = lda_u32(add64(v524, splat64(324u64 as u64)), v111);
					v528 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v532 = add_r(v526, splat(128u32.wrapping_mul(v528.wrapping_mul(8u32).wrapping_add(7u32)) as u32));
					if v112 {
						v535 = 0u32;
						'l104: loop {
							v537 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v538 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v537 as u32));
							v539 = 4u32.wrapping_mul(v535);
							v542 = add64(v538, splat64(((344u32.wrapping_add(v539) as u64)) as u64));
							v543 = (((v522 as u64)) as *const u32).read_unaligned();
							v544 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v543 as u32));
							v548 = lda_u32(add64(v544, cat_w(add_r(v532, splat(v539 as u32)), R([vdupq_n_u32(0); 2]))), v111);
							sta_u32(v542, v111, v548);
							if v112 {
								v565 = v535.wrapping_add(1u32);
								if v112 {
									if ((v565 < 32u32)) {
										v535 = v565;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v551 = v78.wrapping_add(36u64);
				v552 = (((v551 as u64)) as *const u32).read_unaligned();
				v553 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, splat(v552 as u32));
				v554 = (((v64 as u64)) as *const u64).read_unaligned();
				v555 = (((v551 as u64)) as *const u32).read_unaligned();
				v556 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v554, splat(v555 as u32));
				v558 = lda_u64(add64(v556, splat64(24u64 as u64)), v111);
				v559 = (l64(v553)[first(&v111)] as u64);
				v560 = (l64(v558)[first(&v111)] as u64);
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v559, v560);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_gone`, called.
pub(super) unsafe fn i4bfd4e7a8253806d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	v2 = k;
	v15 = (l64(a0)[first(&v2)] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v2, v17);
	v19 = (l64(a1)[first(&v2)] as u64);
	v21 = eq64(a1, splat64(v19 as u64));
	v22 = bic_r(v2, v21);
	v23 = orr_r(v18, v22);
	v24 = (l64(a2)[first(&v2)] as u64);
	v26 = eq64(a2, splat64(v24 as u64));
	v27 = bic_r(v2, v26);
	v28 = orr_r(v23, v27);
	v29 = any(&v28);
	if v29 {
		'b5: {
			v31 = lda_u64(a1, v2);
			v32 = lda_u64(a1, v2);
			v34 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
			v36 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
			v38 = lda_u32(add64(v32, splat64(28u64 as u64)), v2);
			v40 = cne_r(v38, splat(0u32 as u32));
			v41 = bic_r(v2, v40);
			v42 = bsl_r(v41, v34, v36);
			v47 = lda_u32(add64(v31, cat_w(add_r(v42, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
			v48 = fla(cx.fp as u64 + 9472, 24);
			v49 = lda_u64(a1, v2);
			v51 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
			v52 = mul_r(splat(4u32 as u32), v47);
			v56 = lda_u32(add64(v49, cat_w(add_r(v51, v52), R([vdupq_n_u32(0); 2]))), v2);
			v57 = fla(cx.fp as u64 + 10240, 24);
			v58 = any(&v22);
			if v58 {
				i894d67b08ff66216(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v56);
				v63 = fla(cx.fp as u64 + 14848, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 14848), iota(0), 24), &v2, 24);
				break 'b5;
			} else {
				i180c2997cfe418bb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v19, v56);
				v67 = fla(cx.fp as u64 + 14848, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 14848), iota(0), 24), &v2, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 9472), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v2, 24);
		v71 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
		v72 = sub_r(a3, v71);
		v73 = fla(cx.fp as u64 + 9488, 24);
		v74 = ld_u32(((cx.fp as u64 + 9488)) as *const u8, iota(0), 24);
		v76 = cge_r(v72, v74);
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v77);
		v79 = any(&v78);
		if v79 {
			v81 = add64(a2, splat64(352u64 as u64));
			v82 = lda_u64(v81, v78);
			v83 = lo::<2, 4>(v82);
			v84 = fla(cx.fp as u64 + 9492, 24);
			v85 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
			v86 = add_r(v85, v72);
			v87 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
			v88 = i69c27ddb7db85c62(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v78, a0, a1, v87);
			v89 = add_r(v83, splat(40u32 as u32));
			v91 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v78, a2, v89, v86, 0u32, v88);
			v92 = lda_u64(v81, v78);
			v93 = lo::<2, 4>(v92);
			v94 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
			v95 = add_r(v94, v72);
			v96 = lda_u64(a1, v78);
			v98 = lda_u32(add64(a1, splat64(44u64 as u64)), v78);
			v102 = lda_u32(add64(v96, cat_w(add_r(v98, v52), R([vdupq_n_u32(0); 2]))), v78);
			v103 = add_r(v93, splat(40u32 as u32));
			v105 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v78, a2, v103, v95, 1u32, cat_w(v102, R([vdupq_n_u32(0); 2])));
			return ;
		} else {
			return ;
		}
	} else {
		i84cb099655d20d6e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, v24, a3);
		return ;
	}
}

