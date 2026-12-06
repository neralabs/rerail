//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `k0_shape`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3aba0fdba903e369(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v48: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v161: R<2>;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v225: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<4>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v371: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v283: R<4>;
	let mut v288: R<2>;
	let mut v290: R<4>;
	let mut v293: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v373: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<2>;
	let mut v397: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v300: R<4>;
	let mut v305: R<2>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v312: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v418: R<2>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v426: R<4>;
	let mut v431: R<2>;
	let mut v432: R<4>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v438: R<2>;
	let mut v440: R<4>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v40 = lda_u32(add64(a0, splat64(284u64 as u64)), v3);
	(v42, v43, v44, v45) = (v3, v40, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v46 = any(&v42);
			if v46 {
				v55 = cgt_r(v43, splat(0u32 as u32));
				v56 = and_r(v42, v55);
				v57 = any(&v56);
				if v57 {
					'b13: {
						v60 = add64(a0, splat64(272u64 as u64));
						v61 = lda_u64(v60, v56);
						v62 = add64(a0, splat64(280u64 as u64));
						v63 = lda_u32(v62, v56);
						v66 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v63, splat(1u32 as u32))));
						v67 = lda_u64(v60, v56);
						v68 = lda_u32(v62, v56);
						v73 = lda_u32(add64(v67, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v56);
						v75 = add_r(v66, mul_r(splat(36u32 as u32), v73));
						v76 = sub_r(v43, splat(1u32 as u32));
						v77 = mul_r(splat(2u32 as u32), v76);
						v83 = lda_u32(add64(v61, cat_w(add_r(v75, mul_r(splat(4u32 as u32), add_r(v77, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
						v85 = lda_u32(add64(a0, splat64(288u64 as u64)), v56);
						v87 = cne_r(v83, v85);
						v88 = and_r(v56, v87);
						v89 = orr_r(v44, v88);
						v90 = bic_r(v56, v89);
						v91 = any(&v90);
						if v91 {
							v94 = lda_u64(v60, v90);
							v95 = lda_u32(v62, v90);
							v98 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v95, splat(1u32 as u32))));
							v99 = lda_u64(v60, v90);
							v100 = lda_u32(v62, v90);
							v105 = lda_u32(add64(v99, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v100)), R([vdupq_n_u32(0); 2]))), v90);
							v107 = add_r(v98, mul_r(splat(36u32 as u32), v105));
							v113 = lda_u32(add64(v94, cat_w(add_r(v107, mul_r(splat(4u32 as u32), add_r(v77, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v90);
							v114 = if2150695e3565413(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v90, a0, v113);
							v115 = v114;
							v116 = and_r(v90, v115);
							v117 = bic_r(v90, v116);
							v118 = any(&v117);
							if v118 {
								v127 = lda_u64(add64(a0, splat64(24u64 as u64)), v117);
								v128 = add64(a0, splat64(8u64 as u64));
								v129 = lda_u64(v128, v117);
								v130 = add64(a0, splat64(40u64 as u64));
								v131 = lda_u64(v128, v117);
								v132 = i48a764a0dd16b95a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v117, v129, v130, v131, v113);
								v137 = lda_u32(add64(v127, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v132)), R([vdupq_n_u32(0); 2]))), v117);
								v140 = ceq_r(and_r(v137, splat(65535u32 as u32)), splat(21u32 as u32));
								v141 = and_r(v117, v140);
								v142 = bsl_r(v141, v113, v45);
								v143 = orr_r(v89, v117);
								(v121, v122) = (v143, v142);
								break 'b13;
							} else {
								(v121, v122) = (v89, v45);
								break 'b13;
							}
						} else {
							(v121, v122) = (v89, v45);
							break 'b13;
						}
					}
					v123 = bic_r(v56, v121);
					v124 = any(&v123);
					if v124 {
						(v42, v43, v44, v45) = (v123, v76, v121, v122);
						continue 'l1;
					} else {
						v48 = v122;
						break 'b6;
					}
				} else {
					v48 = v45;
					break 'b6;
				}
			} else {
				v48 = v45;
				break 'b6;
			}
		}
		'b14: {
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = bic_r(v3, v50);
			v52 = any(&v51);
			if v52 {
				v148 = i4e7008642499de96(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v51, a0, v48, 26u32);
				v149 = bsl_r(v51, v148, splat(4294967295u32 as u32));
				v152 = v149;
				break 'b14;
			} else {
				v152 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v154 = ceq_r(v152, splat(4294967295u32 as u32));
			v155 = and_r(v3, v154);
			v156 = any(&v155);
			if v156 {
				sta_u32(a3, v155, a2);
				(v161, v162) = (v155, 14u32);
				break 'b19;
			} else {
				(v161, v162) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v163 = bic_r(v3, v161);
			v164 = any(&v163);
			if v164 {
				v166 = fla((cx.fp as u64).wrapping_add(1536), 8);
				v167 = i7d08255d13ec9ca5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v163, a0, v152, v166, a3);
				v169 = cne_r(v167, splat(4294967295u32 as u32));
				v170 = and_r(v163, v169);
				v171 = bsl_r(v170, v167, splat(v162 as u32));
				v172 = orr_r(v161, v170);
				v173 = bic_r(v163, v172);
				v174 = any(&v173);
				if v174 {
					v179 = add64(a0, splat64(8u64 as u64));
					v180 = lda_u64(v179, v173);
					v181 = add64(a0, splat64(40u64 as u64));
					v182 = lda_u64(v179, v173);
					v183 = i02a58ce991e39657(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v173, v180, v181, v182, a2);
					(v186, v187, v188, v189, v190, v191, v192) = (v173, v183, v172, v171, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v193 = any(&v186);
							if v193 {
								v204 = cne_r(v187, splat(4294967295u32 as u32));
								v205 = and_r(v186, v204);
								v206 = any(&v205);
								if v206 {
									'b35: {
										v209 = i6d91d214a3c012ae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v205, a0, v187);
										v210 = ceq_r(v209, R([vdupq_n_u32(0); 2]));
										v211 = v210;
										v212 = bic_r(v205, v211);
										v213 = any(&v212);
										if v213 {
											v217 = lda_u64(add64(a0, splat64(24u64 as u64)), v212);
											v218 = lda_u64(v179, v212);
											v219 = lda_u64(v179, v212);
											v220 = i48a764a0dd16b95a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v212, v218, v181, v219, v187);
											v225 = lda_u32(add64(v217, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v220)), R([vdupq_n_u32(0); 2]))), v212);
											v230 = bsl_r(v212, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v225, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v210);
											v233 = v230;
											break 'b35;
										} else {
											v233 = v210;
											break 'b35;
										}
									}
									'b43: {
										v234 = v233;
										v235 = and_r(v205, v234);
										v236 = bic_r(v205, v235);
										v237 = bic_r(v236, v188);
										v238 = any(&v237);
										if v238 {
											'b46: {
												v241 = lda_u64(add64(a0, splat64(24u64 as u64)), v237);
												v242 = lda_u64(v179, v237);
												v243 = lda_u64(v179, v237);
												v244 = i48a764a0dd16b95a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v237, v242, v181, v243, v187);
												v249 = lda_u32(add64(v241, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v244)), R([vdupq_n_u32(0); 2]))), v237);
												v252 = cne_r(and_r(v249, splat(65535u32 as u32)), splat(41u32 as u32));
												v253 = and_r(v237, v252);
												v254 = any(&v253);
												if v254 {
													sta_u32(a3, v253, a2);
													v266 = bsl_r(v253, splat(15u32 as u32), v189);
													v267 = orr_r(v188, v253);
													(v270, v271) = (v267, v266);
													break 'b46;
												} else {
													(v270, v271) = (v188, v189);
													break 'b46;
												}
											}
											v272 = bic_r(v237, v235);
											v273 = bic_r(v272, v270);
											v274 = any(&v273);
											if v274 {
												'b59: {
													v277 = ceq_r(v190, splat(0u32 as u32));
													v278 = and_r(v273, v277);
													v279 = any(&v278);
													if v279 {
														v283 = lda_u64(add64(a0, splat64(16u64 as u64)), v278);
														v288 = lda_u32(add64(v283, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v187)), R([vdupq_n_u32(0); 2]))), v278);
														v290 = bsl_w(v278, cat_w(v288, R([vdupq_n_u32(0); 2])), v191);
														v293 = v290;
														break 'b59;
													} else {
														v293 = v191;
														break 'b59;
													}
												}
												'b65: {
													v295 = ceq_r(v190, splat(1u32 as u32));
													v296 = and_r(v273, v295);
													v297 = any(&v296);
													if v297 {
														v300 = lda_u64(add64(a0, splat64(16u64 as u64)), v296);
														v305 = lda_u32(add64(v300, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v187)), R([vdupq_n_u32(0); 2]))), v296);
														v307 = bsl_w(v296, cat_w(v305, R([vdupq_n_u32(0); 2])), v192);
														v310 = v307;
														break 'b65;
													} else {
														v310 = v192;
														break 'b65;
													}
												}
												v312 = bsl_r(v273, add_r(v190, splat(1u32 as u32)), v190);
												(v257, v258, v259, v260, v261) = (v270, v271, v312, v293, v310);
												break 'b43;
											} else {
												(v257, v258, v259, v260, v261) = (v270, v271, v190, v191, v192);
												break 'b43;
											}
										} else {
											(v257, v258, v259, v260, v261) = (v188, v189, v190, v191, v192);
											break 'b43;
										}
									}
									v262 = bic_r(v205, v257);
									v263 = any(&v262);
									if v263 {
										v314 = lda_u64(v179, v262);
										v315 = lda_u64(v179, v262);
										v316 = ibf112c2637b150e0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v262, v314, v181, v315, v187);
										v317 = lda_u64(v179, v262);
										v318 = lda_u64(v179, v262);
										v319 = ibf112c2637b150e0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v262, v317, v181, v318, a2);
										v321 = clt_r(v316, v319);
										v322 = bic_r(v262, v321);
										v323 = bsl_r(v322, splat(4294967295u32 as u32), v316);
										(v186, v187, v188, v189, v190, v191, v192) = (v262, v323, v257, v258, v259, v260, v261);
										continue 'l25;
									} else {
										(v195, v196, v197, v198, v199) = (v257, v261, v259, v258, v260);
										break 'b30;
									}
								} else {
									(v195, v196, v197, v198, v199) = (v188, v192, v190, v189, v191);
									break 'b30;
								}
							} else {
								(v195, v196, v197, v198, v199) = (v188, v192, v190, v189, v191);
								break 'b30;
							}
						}
						v200 = bic_r(v173, v195);
						v201 = any(&v200);
						if v201 {
							'b40: {
								v326 = add64(a0, splat64(232u64 as u64));
								v327 = lda_u64(v326, v200);
								v328 = eq64(v196, v327);
								v329 = v328;
								v330 = and_r(v200, v329);
								v331 = lda_u64(v326, v330);
								v333 = and_r(v328, ne64(v331, splat64((0i64 as i64) as u64)));
								v335 = and_r(v333, ceq_r(v197, splat(3u32 as u32)));
								v336 = add64(a0, splat64(240u64 as u64));
								v337 = lda_u64(v336, v200);
								v338 = eq64(v196, v337);
								v339 = v338;
								v340 = and_r(v200, v339);
								v341 = lda_u64(v336, v340);
								v343 = and_r(v338, ne64(v341, splat64((0i64 as i64) as u64)));
								v344 = clt_r(v197, splat(3u32 as u32));
								v348 = orr_r(v344, ceq_r(orr_r(v335, v343), R([vdupq_n_u32(0); 2])));
								v349 = and_r(v200, v348);
								v350 = any(&v349);
								if v350 {
									sta_u32(a3, v349, a2);
									v354 = bsl_r(v349, splat(15u32 as u32), v198);
									v355 = orr_r(v195, v349);
									(v358, v359) = (v355, v354);
									break 'b40;
								} else {
									(v358, v359) = (v195, v198);
									break 'b40;
								}
							}
							v360 = bic_r(v200, v358);
							v361 = any(&v360);
							if v361 {
								v363 = lda_u64(v179, v360);
								v364 = lda_u64(v179, v360);
								v365 = i02a58ce991e39657(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v360, v363, v181, v364, a2);
								(v368, v369, v370) = (v360, v365, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v371 = any(&v368);
										if v371 {
											v376 = cne_r(v369, splat(4294967295u32 as u32));
											v377 = and_r(v368, v376);
											v378 = any(&v377);
											if v378 {
												'b64: {
													v381 = i6d91d214a3c012ae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v377, a0, v369);
													v382 = ceq_r(v381, R([vdupq_n_u32(0); 2]));
													v383 = v382;
													v384 = bic_r(v377, v383);
													v385 = any(&v384);
													if v385 {
														v389 = lda_u64(add64(a0, splat64(24u64 as u64)), v384);
														v390 = lda_u64(v179, v384);
														v391 = lda_u64(v179, v384);
														v392 = i48a764a0dd16b95a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v384, v390, v181, v391, v369);
														v397 = lda_u32(add64(v389, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v392)), R([vdupq_n_u32(0); 2]))), v384);
														v402 = bsl_r(v384, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v397, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v382);
														v405 = v402;
														break 'b64;
													} else {
														v405 = v382;
														break 'b64;
													}
												}
												'b70: {
													v406 = v405;
													v407 = and_r(v377, v406);
													v408 = bic_r(v377, v407);
													v409 = bic_r(v408, v358);
													v410 = any(&v409);
													if v410 {
														'b71: {
															v413 = cge_r(v370, splat(2u32 as u32));
															v414 = and_r(v409, v413);
															v415 = any(&v414);
															if v415 {
																v423 = lda_u64(add64(a0, splat64(176u64 as u64)), v414);
																v424 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
																v426 = lda_u64(add64(a0, splat64(16u64 as u64)), v414);
																v431 = lda_u32(add64(v426, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v369)), R([vdupq_n_u32(0); 2]))), v414);
																v432 = cat_w(v431, R([vdupq_n_u32(0); 2]));
																i4282de5bf59425e4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v414, a1, 8u32, v423, v424, v199, v196, v432, cat_w(a2, R([vdupq_n_u32(0); 2])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v438 = bsl_r(v409, add_r(v370, splat(1u32 as u32)), v370);
														v418 = v438;
														break 'b70;
													} else {
														v418 = v370;
														break 'b70;
													}
												}
												v419 = bic_r(v377, v358);
												v420 = any(&v419);
												if v420 {
													v440 = lda_u64(v179, v419);
													v441 = lda_u64(v179, v419);
													v442 = ibf112c2637b150e0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v419, v440, v181, v441, v369);
													v443 = lda_u64(v179, v419);
													v444 = lda_u64(v179, v419);
													v445 = ibf112c2637b150e0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v419, v443, v181, v444, a2);
													v447 = clt_r(v442, v445);
													v448 = bic_r(v419, v447);
													v449 = bsl_r(v448, splat(4294967295u32 as u32), v442);
													(v368, v369, v370) = (v419, v449, v418);
													continue 'l49;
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
									v373 = bsl_r(v360, splat(4294967295u32 as u32), v359);
									v177 = v373;
									break 'b24;
								}
							} else {
								v177 = v359;
								break 'b24;
							}
						} else {
							v177 = v198;
							break 'b24;
						}
					}
				} else {
					v177 = v171;
					break 'b24;
				}
			} else {
				v177 = splat(v162 as u32);
				break 'b24;
			}
		}
		return v177;
	}
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3b54c5d4bcec8bb8(cx: Cx) {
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
	i98d1022a5b5423c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_kf`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3b73c6b1ecf7c1ee(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64).wrapping_add(7936);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8112);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64).wrapping_add(8116);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64).wrapping_add(8120);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64).wrapping_add(8124);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64).wrapping_add(8128);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64).wrapping_add(8132);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64).wrapping_add(8136);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64).wrapping_add(8140);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(8144);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64).wrapping_add(14848);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3b994f454c434d6a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v166: u32;
	let mut v170: R<2>;
	let mut v172: R<4>;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v11, v92);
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
		v103 = and_r(v11, v102);
		v104 = bic_r(v11, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = i2298bc2a6b8fbcac(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v118, v124, v121, v85, v125, 3u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = (((v71.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v148 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v147);
				v149 = (cx.fp as u64).wrapping_add(22528);
				ifa8d67ca11f4601d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v71, v138, v141, 8u32, v143, v145, v148);
				v151 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 56);
				core::ptr::copy((v149 as u64) as *const u8, (v135 as u64) as *mut u8, 56);
				v155 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v156 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v155);
				v158 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v159 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v158);
				v160 = (((v122 as u64)) as *const u32).read_unaligned();
				v161 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v160);
				v162 = (((v136 as u64)) as *const u32).read_unaligned();
				v163 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v162);
				v164 = i02a16937e3696bf8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v118, v156, v159, v161, v163, v135, v121, v85, v126, 3u32);
				v166 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v170 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v166 as u32), v85), splat(3u32 as u32))));
				v172 = add64(splat64(v121 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v170); stj_u32(v131, orr_r(splat(805306368u32 as u32), v164), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `stats_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3be764cc6c03712d(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v60: u32;
	let mut v70: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: u64;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64).wrapping_add(7168);
	v23 = v22.wrapping_add(40u64);
	v24 = (cx.fp as u64).wrapping_add(16640);
	id7e3ba4c1fb88747(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
	v26 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 248);
	core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 248);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v22 as u64)) as *mut u32).write_unaligned(((v30 as u32)));
	v33 = (cx.fp as u64).wrapping_add(7172);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(((v35 as u32)));
	v38 = (cx.fp as u64).wrapping_add(7176);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
	v43 = (cx.fp as u64).wrapping_add(7180);
	(((v43 as u64)) as *mut u32).write_unaligned(v21);
	v45 = (cx.fp as u64).wrapping_add(7184);
	(((v45 as u64)) as *mut u32).write_unaligned(6u32);
	v47 = (cx.fp as u64).wrapping_add(7188);
	(((v47 as u64)) as *mut u32).write_unaligned(2u32);
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = v22.wrapping_add(24u64);
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = v51.wrapping_add(v53);
			if ((v50 == 0u32)) {
				v60 = i111ade2b4d718860(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = (((v22.wrapping_add(v53) as u64)) as *const u32).read_unaligned();
				v68 = (((a1.wrapping_add(((v63.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			(((v54 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
						continue 'l1;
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
		v57 = (cx.fp as u64).wrapping_add(25088);
		core::ptr::copy((v22 as u64) as *const u8, (v57 as u64) as *mut u8, 288);
		return ;
	}
}

/// `src_item`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3bec3a53a4c09644(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<2>;
	let mut v13: R<2>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v49: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v78: u32;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v82: u64;
	let mut v84: R<2>;
	let mut v95: u32;
	v2 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(7680);
	v21 = (cx.fp as u64).wrapping_add(10240);
	ic7eb3b8100b2771c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v17);
	v23 = (cx.fp as u64).wrapping_add(27648);
	core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
	core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
	v27 = (((v21.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v29 = (((v21.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v31 = (((v21.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v21.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41) = (v31, v29, a1, 0u32, v27, v13, v33);
	'l1: loop {
		'b9: {
			'b4: {
				v42 = v35.wrapping_sub(v36);
				v43 = ibcfb42db85d84465(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v20);
				v44 = v42.wrapping_add(v43);
				if ((v37 < v44)) {
					break 'b4;
				} else {
					if ((v38.wrapping_add(1u32) == v19)) {
						break 'b4;
					} else {
						v56 = v37.wrapping_sub(v44);
						v57 = (cx.fp as u64).wrapping_add(13568);
						ic7eb3b8100b2771c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v41);
						core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 80);
						core::ptr::copy((v57 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
						v62 = (((v57.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
						v64 = (((v57.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v66 = (((v57.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v57.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						(v86, v87, v88, v89, v90, v91) = (v40, v66, v64, v56, v62, v68);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v37 >= v42)) as u8));
				v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v49 {
					v71 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v74 = i1741e71e1c513482(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v2, v39, 0u32, v71.wrapping_add(v37).wrapping_sub(v42), 1u32, 0u64);
					v76 = (((v74 as i64)) as u32);
					v80 = v76;
					break 'b10;
				} else {
					v78 = v36.wrapping_add(v37);
					v80 = v78;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v80);
			v82 = (cx.fp as u64).wrapping_add(16384);
			core::ptr::copy((v20 as u64) as *const u8, (v82 as u64) as *mut u8, 80);
			v84 = orr_r(v40, v2);
			(v86, v87, v88, v89, v90, v91) = (v84, v35, v36, v37, v39, v41);
			break 'b9;
		}
		v92 = bic_r(v2, v86);
		v93 = any(&v92);
		if v93 {
			v95 = v38.wrapping_add(1u32);
			if v93 {
				(v35, v36, v37, v38, v39, v40, v41) = (v87, v88, v89, v95, v90, v86, v91);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3bf0216d4b10bed4(cx: Cx) {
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
	i15213fbc5069dda9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3c1c63c88f1d9fce(cx: Cx) {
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
	ie0363f2de33deccb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `intern_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3c95f4ccb7524582(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i304d09ca678ca9ca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `text_len`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3cbeb5cfb014270e(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v34: bool;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v7 = (cx.fp as u64).wrapping_add(768);
		(((v7 as u64)) as *mut u32).write_unaligned(v6);
		v9 = (cx.fp as u64).wrapping_add(1024);
		v10 = i0dadbd2aa9540ac7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, v7, v9);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (v10 != 4294967295u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v23 {
			(v13, v14) = (v10, 0u32);
			'l6: loop {
				v15 = v14.wrapping_add(v13);
				v16 = any(&v0);
				if v16 {
					'b12: {
						v27 = i0dadbd2aa9540ac7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, v7, v9);
						v28 = (v27 != 0u32);
						if v28 {
							v31 = (v27 != 4294967295u32);
							v34 = v31;
							break 'b12;
						} else {
							v34 = v28;
							break 'b12;
						}
					}
					if v34 {
						(v13, v14) = (v27, v15);
						continue 'l6;
					} else {
						v18 = v15;
						break 'b7;
					}
				} else {
					v18 = v15;
					break 'b7;
				}
			}
		} else {
			v18 = 0u32;
			break 'b7;
		}
	}
	return v18;
}

/// `enc_join`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3cfab27e20bd21ba(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: i64;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v74: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v196: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v199: u32;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v206: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	v4 = k;
	v35 = lda_u64(add64(a0, splat64(248u64 as u64)), v4);
	v36 = fla((cx.fp as u64).wrapping_add(13056), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(13064), 88);
	v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	{ let i = words2(iota(0)); stj_u64(v4, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(13072), 88);
	v42 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
	{ let i = words2(iota(0)); stj_u64(v4, v42, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v44 = add64(v36, splat64(40u64 as u64));
	v45 = (!0u64);
	v46 = (cx.fp as u64).wrapping_add(22016);
	v47 = v46.wrapping_add(0u64);
	(((v47 as u64)) as *mut u64).write_unaligned(v45);
	v49 = v46.wrapping_add(8u64);
	(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v51 = (cx.fp as u64).wrapping_add(15872);
	core::ptr::copy((v46 as u64) as *const u8, (v51 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v51 as u64); 8], &v4, 16);
	v54 = add64(v36, splat64(56u64 as u64));
	(((v47 as u64)) as *mut u64).write_unaligned(0u64);
	(((v49 as u64)) as *mut i64).write_unaligned(v39);
	v57 = (cx.fp as u64).wrapping_add(16384);
	core::ptr::copy((v46 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v57 as u64); 8], &v4, 16);
	v60 = fla((cx.fp as u64).wrapping_add(13128), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(13136), 88);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(13140), 88);
	v65 = add64(a1, splat64(20u64 as u64));
	v66 = lda_u32(v65, v4);
	{ let i = words2(iota(0)); stj_u32(v4, v66, |j| (((cx.fp as u64).wrapping_add(13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	(v69, v70, v71) = (v4, 0u32, splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v72 = any(&v69);
			if v72 {
				v82 = v70.wrapping_mul(128u32);
				v83 = lda_u32(v65, v69);
				v85 = clt_r(splat(v82 as u32), v83);
				v86 = and_r(v69, v85);
				v87 = any(&v86);
				if v87 {
					v91 = lda_u32(add64(a1, splat64(24u64 as u64)), v86);
					v93 = lda_u32(add64(a1, splat64(28u64 as u64)), v86);
					v95 = add_r(v91, mul_r(splat(v70 as u32), v93));
					v96 = lda_u32(v65, v86);
					v97 = sub_r(v96, splat(v82 as u32));
					v99 = clt_r(splat(128u32 as u32), v97);
					v100 = bic_r(v86, v99);
					v101 = bsl_r(v100, v97, splat(128u32 as u32));
					v104 = lda_u64(add64(v35, cat_w(v95, R([vdupq_n_u32(0); 2]))), v86);
					v108 = lda_u64(add64(v35, cat_w(add_r(v95, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 16);
					v113 = lda_u64(add64(v35, cat_w(add_r(v95, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v113, |j| (((cx.fp as u64).wrapping_add(18432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v115 = fla((cx.fp as u64).wrapping_add(18440), 16);
					v119 = lda_u64(add64(v35, cat_w(add_r(v95, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v119, |j| (((cx.fp as u64).wrapping_add(18440)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v121 = fla((cx.fp as u64).wrapping_add(18944), 16);
					v125 = lda_u64(add64(v35, cat_w(add_r(v95, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v125, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v127 = fla((cx.fp as u64).wrapping_add(18952), 16);
					v131 = lda_u64(add64(v35, cat_w(add_r(v95, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v131, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v136 = lda_u32(add64(v35, cat_w(add_r(v95, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					v139 = add64(v35, cat_w(add_r(v95, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
					v140 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					sta_u64(v139, v86, v140);
					v144 = add64(v35, cat_w(add_r(v95, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
					v145 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					sta_u32(v144, v86, v145);
					v147 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					v149 = lt64s(v104, v147);
					v150 = bic_r(v86, v149);
					v151 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v150, v151, v104), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v154 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					v156 = lt64s(v154, v108);
					v157 = bic_r(v86, v156);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v157, v158, v108), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v161 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					v163 = lt64s(v161, v104);
					v164 = bic_r(v86, v163);
					v165 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v164, v165, v104), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v168 = fla((cx.fp as u64).wrapping_add(19712), 16);
					i0706abdb75acc0e8(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v44, v109);
					v170 = fla((cx.fp as u64).wrapping_add(23040), 16);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(23040), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19712), iota(0), 16), &v86, 16);
					v173 = fla((cx.fp as u64).wrapping_add(20224), 16);
					i79b15ea7a1bcdba8(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v54, v121);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23040), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(20224), iota(0), 16), &v86, 16);
					v177 = and_r(v136, splat(65535u32 as u32));
					v178 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u32(v86, add_r(v178, v177), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v181 = cat_w(v101, R([vdupq_n_u32(0); 2]));
					v182 = v108;
					v184 = sub64(v182, v104);
					v185 = { let w0 = l64(v184); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v189 = mul64(v181, cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v185))), R([vdupq_n_u32(0); 2])));
					v190 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, add64(v190, v189), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v196 = bsl_r(v86, orr_r(v71, cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v71);
					if v87 {
						v199 = v70.wrapping_add(1u32);
						(v69, v70, v71) = (v86, v199, v196);
						continue 'l1;
					} else {
						v74 = v196;
						break 'b6;
					}
				} else {
					v74 = v71;
					break 'b6;
				}
			} else {
				v74 = v71;
				break 'b6;
			}
		}
		'b11: {
			v75 = fla((cx.fp as u64).wrapping_add(13080), 88);
			v76 = lda_u32(v65, v4);
			v78 = ceq_r(v76, splat(0u32 as u32));
			v79 = bic_r(v4, v78);
			v80 = any(&v79);
			if v80 {
				v202 = i73cab208c460f5d3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v79, a0, a1, splat(0u32 as u32));
				v203 = bsl_w(v79, v202, splat64((0i64 as i64) as u64));
				v206 = v203;
				break 'b11;
			} else {
				v206 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			{ let i = words2(iota(0)); stj_u64(v4, v206, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v208 = fla((cx.fp as u64).wrapping_add(13088), 88);
			v209 = lda_u32(v65, v4);
			v211 = ceq_r(v209, splat(0u32 as u32));
			v212 = bic_r(v4, v211);
			v213 = any(&v212);
			if v213 {
				v215 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
				v216 = lda_u32(v65, v212);
				v218 = i73cab208c460f5d3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v212, a0, a1, sub_r(v216, splat(1u32 as u32)));
				v219 = lda_u32(v65, v212);
				v220 = i27e644eb0f546e80(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v212, v215, v218, v219);
				v221 = bsl_w(v212, v220, splat64((0i64 as i64) as u64));
				v224 = v221;
				break 'b14;
			} else {
				v224 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		{ let i = words2(iota(0)); stj_u64(v4, v224, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v227 = add64(v35, cat_w(a2, R([vdupq_n_u32(0); 2])));
		v228 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
		sta_u64(v227, v4, v228);
		v232 = add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
		v233 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
		sta_u64(v232, v4, v233);
		v237 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v238 = fla((cx.fp as u64).wrapping_add(13096), 88);
		v239 = ld_u64(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64(v237, v4, v239);
		v243 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v244 = fla((cx.fp as u64).wrapping_add(13104), 88);
		v245 = ld_u64(((cx.fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64(v243, v4, v245);
		v249 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v250 = fla((cx.fp as u64).wrapping_add(13112), 88);
		v251 = ld_u64(((cx.fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64(v249, v4, v251);
		v255 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v256 = fla((cx.fp as u64).wrapping_add(13120), 88);
		v257 = ld_u64(((cx.fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64(v255, v4, v257);
		v261 = add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
		v262 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
		sta_u64(v261, v4, v262);
		v266 = add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
		v267 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
		sta_u32(v266, v4, v267);
		v271 = add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
		v272 = ld_u32(((cx.fp as u64).wrapping_add(13140)) as *const u8, iota(0), 88);
		sta_u32(v271, v4, v272);
		v276 = add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2])));
		v277 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
		sta_u64(v276, v4, v277);
		v281 = add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2])));
		v282 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
		sta_u64(v281, v4, v282);
		v286 = add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2])));
		v287 = ld_u64(((cx.fp as u64).wrapping_add(13088)) as *const u8, iota(0), 88);
		sta_u64(v286, v4, v287);
		v291 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v292 = v74;
		v293 = bic_r(v4, v292);
		sta_u32(v291, v4, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3d0ecf30babfdf60(cx: Cx) {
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
	i57df02b5c76d2d4f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3d21a24947d8d024(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v33: R<4>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words2(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 2]))));
		{ let i = words2(v29); stj_u32(v0, (lo::<2, 4>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `rr_counted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3d3c071f24bfc993(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: bool;
	let mut v41: bool;
	'b3: {
		v0 = k;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(8u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = a0.wrapping_add(40u64);
		v17 = (((v14 as u64)) as *const u64).read_unaligned();
		v18 = i2e1227397afd0974(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v15, v16, v17, a1);
		v23 = (((v13.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (!((((v23 & 2147483648u32)) != 0u32)));
		if v26 {
			v28 = (((v12 as u64)) as *const u64).read_unaligned();
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v30 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = i2e1227397afd0974(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v29, v16, v30, a1);
			v36 = (((v28.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v31)) as u64))) as u64)) as *const u32).read_unaligned();
			v38 = (((v36 & 65535u32)) < 51u32);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v26;
			break 'b3;
		}
	}
	return v41;
}

/// `rl_head`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3d5ea86e6c98b93f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = ia2ab0056cc40435f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3d732b6c0d1b17e8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v34: u32;
	let mut v31: u32;
	let mut v32: u32;
	'b5: {
		v1 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			'b6: {
				v19 = i67ecdfcd13dda8ae(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, a3);
				v21 = (v19.wrapping_shr(32u64 as u32) as u32);
				v23 = ife885773e567569c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, v21, ((v19 as u32)), 0u32, 1u32, a3);
				if ((v23 < 1u32)) {
					v31 = 1u32;
					break 'b6;
				} else {
					v31 = v23;
					break 'b6;
				}
			}
			v32 = icf7a48f77bf63ab9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v31);
			v34 = v32;
			break 'b5;
		} else {
			v26 = i923f71ce9898a0f4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v27 = icf7a48f77bf63ab9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v26);
			v34 = v27;
			break 'b5;
		}
	}
	return v34;
}

/// `probe_order`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3d9e800eb63d9184(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v96: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v168: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v125: bool;
	let mut v175: bool;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v177: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v120: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v197: R<4>;
	let mut v201: R<4>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v331: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v204: u32;
	let mut v211: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v163: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v213: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v362: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v265: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v252: R<2>;
	let mut v273: bool;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v281: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v291: R<2>;
	let mut v296: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<2>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v6);
		v30 = a1;
		v32 = sub64(v30, v29);
		v34 = lo::<2, 4>(({ let w0 = l64(v32); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
		v35 = add_r(v34, splat(40u32 as u32));
		v39 = lda_u32(add64(v29, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v40 = add_r(v34, splat(56u32 as u32));
		v44 = lda_u32(add64(v29, cat_w(add_r(v40, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v45 = add64(a0, splat64(340u64 as u64));
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v51 = lda_u32(add64(v29, cat_w(v35, R([vdupq_n_u32(0); 2]))), v6);
		sta_u32(v45, v6, (lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v67 = lda_u32(add64(v29, cat_w(v40, R([vdupq_n_u32(0); 2]))), v59);
			v71 = lo::<2, 4>(add64(v64, mul64(sx64(v67), splat64((8i64 as i64) as u64))));
			(v94, v95) = (v59, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v96 = any(&v94);
					if v96 {
						'b14: {
							v98 = clt_r(v95, v44);
							v99 = v98;
							v100 = and_r(v94, v99);
							v101 = any(&v100);
							if v101 {
								v108 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v95)), R([vdupq_n_u32(0); 2]))), v100);
								v109 = i8a06091ca7ec91c4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v100, a0, 0u32);
								v111 = bsl_r(v100, lt64s(v108, v109), v98);
								v114 = v111;
								break 'b14;
							} else {
								v114 = v98;
								break 'b14;
							}
						}
						v115 = v114;
						v116 = and_r(v94, v115);
						v117 = any(&v116);
						if v117 {
							v120 = bsl_r(v116, add_r(v95, splat(1u32 as u32)), v95);
							(v94, v95) = (v116, v120);
							continue 'l3;
						} else {
							(v123, v124) = (v59, v95);
							break 'b11;
						}
					} else {
						(v123, v124) = (v59, v95);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v125 = any(&v123);
						if v125 {
							'b30: {
								v141 = clt_r(v124, v44);
								v142 = v141;
								v143 = and_r(v123, v142);
								v144 = any(&v143);
								if v144 {
									v151 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v124)), R([vdupq_n_u32(0); 2]))), v143);
									v152 = i8a06091ca7ec91c4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v143, a0, 0u32);
									v154 = bsl_r(v143, eq64(v151, v152), v141);
									v157 = v154;
									break 'b30;
								} else {
									v157 = v141;
									break 'b30;
								}
							}
							v158 = v157;
							v159 = and_r(v123, v158);
							v160 = any(&v159);
							if v160 {
								v163 = bsl_r(v159, add_r(v124, splat(1u32 as u32)), v124);
								(v123, v124) = (v159, v163);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v128 = cgt_r(v95, splat(0u32 as u32));
					v129 = bic_r(v59, v128);
					v133 = bsl_r(v59, mul_r(bsl_r(v129, splat(0u32 as u32), sub_r(v95, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
					v134 = mul_r(v124, splat(64u32 as u32));
					v136 = clt_r(v134, v39);
					v137 = bic_r(v59, v136);
					v139 = bsl_r(v59, bsl_r(v137, v39, v134), v39);
					(v74, v75) = (v139, v133);
					break 'b4;
				}
			}
		} else {
			(v74, v75) = (v39, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v77 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v82 = lda_u32(add64(v29, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v83 = cne_r(v82, splat(0u32 as u32));
		v84 = v83;
		v85 = and_r(v6, v84);
		v86 = add64(a0, splat64(304u64 as u64));
		v87 = lda_u32(v86, v85);
		v90 = and_r(v83, cge_r(v87, v77));
		v91 = and_r(v6, v90);
		v92 = any(&v91);
		if v92 {
			(v172, v173, v174) = (v91, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v175 = any(&v172);
					if v175 {
						v192 = clt_r(splat(v173 as u32), v77);
						v193 = and_r(v172, v192);
						v194 = any(&v193);
						if v194 {
							v197 = i8a06091ca7ec91c4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v193, a0, v173);
							v201 = bsl_w(v193, mul64(eor_r(v174, v197), splat64(15485907386658061715u64 as u64)), v174);
							if v194 {
								v204 = v173.wrapping_add(1u32);
								(v172, v173, v174) = (v193, v204, v201);
								continue 'l12;
							} else {
								v177 = v201;
								break 'b28;
							}
						} else {
							v177 = v174;
							break 'b28;
						}
					} else {
						v177 = v174;
						break 'b28;
					}
				}
				v180 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v183 = lda_u32(add64(v29, cat_w(v78, R([vdupq_n_u32(0); 2]))), v91);
				v187 = lo::<2, 4>(add64(v180, mul64(sx64(v183), splat64((1i64 as i64) as u64))));
				v189 = lo::<2, 4>(shr64(v177, (56u64 as u32) % 64));
				(v207, v208, v209, v210) = (v91, v75, v74, v12);
				'l33: loop {
					'b45: {
						v211 = any(&v207);
						if v211 {
							v216 = clt_r(v208, v74);
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b55: {
									v224 = lda_u8(add64(v29, cat_w(add_r(v187, v208), R([vdupq_n_u32(0); 2]))), v217);
									v226 = ceq_r(v224, v189);
									v227 = v226;
									v228 = and_r(v217, v227);
									v229 = any(&v228);
									if v229 {
										v232 = lda_u64(v28, v228);
										v233 = lda_u32(v45, v228);
										v238 = lda_u32(add64(v232, cat_w(add_r(v233, mul_r(splat(4u32 as u32), v208)), R([vdupq_n_u32(0); 2]))), v228);
										v239 = i6be70231629a5792(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v228, a0, v28, v238, v77);
										v241 = bsl_r(v228, ceq_r(v239, splat((0i64 as i32) as u32)), v226);
										v244 = v241;
										break 'b55;
									} else {
										v244 = v226;
										break 'b55;
									}
								}
								v245 = v244;
								v246 = and_r(v217, v245);
								v247 = bsl_r(v246, v208, v209);
								v248 = orr_r(v210, v246);
								v249 = bic_r(v217, v248);
								v250 = any(&v249);
								if v250 {
									v252 = add_r(v208, splat(1u32 as u32));
									(v207, v208, v209, v210) = (v249, v252, v247, v248);
									continue 'l33;
								} else {
									v213 = v247;
									break 'b45;
								}
							} else {
								v213 = v209;
								break 'b45;
							}
						} else {
							v213 = v209;
							break 'b45;
						}
					}
					if v92 {
						'b62: {
							v256 = clt_r(v213, v74);
							v257 = and_r(v91, v256);
							v258 = any(&v257);
							if v258 {
								v261 = add_r(v213, splat(1u32 as u32));
								v262 = bsl_r(v257, v261, v213);
								(v271, v272) = (v257, v262);
								'l61: loop {
									'b69: {
										v273 = any(&v271);
										if v273 {
											v275 = clt_r(v272, v74);
											v276 = v275;
											v277 = and_r(v271, v276);
											v281 = lda_u8(add64(v29, cat_w(add_r(v187, v272), R([vdupq_n_u32(0); 2]))), v277);
											v285 = and_r(v275, ceq_r(v281, v189));
											v286 = and_r(v271, v285);
											v287 = any(&v286);
											if v287 {
												v291 = bsl_r(v286, add_r(v272, splat(1u32 as u32)), v272);
												(v271, v272) = (v286, v291);
												continue 'l61;
											} else {
												(v294, v295) = (v257, v272);
												break 'b69;
											}
										} else {
											(v294, v295) = (v257, v272);
											break 'b69;
										}
									}
									'l69: loop {
										v296 = any(&v294);
										if v296 {
											'b74: {
												v298 = cgt_r(v295, v261);
												v299 = v298;
												v300 = and_r(v294, v299);
												v301 = any(&v300);
												if v301 {
													v304 = sub_r(v295, splat(1u32 as u32));
													v305 = lda_u64(v28, v300);
													v306 = lda_u32(v45, v300);
													v311 = lda_u32(add64(v305, cat_w(add_r(v306, mul_r(splat(4u32 as u32), v304)), R([vdupq_n_u32(0); 2]))), v300);
													v312 = i6be70231629a5792(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v300, a0, v28, v311, v77);
													v314 = bsl_r(v300, cne_r(v312, splat((0i64 as i32) as u32)), v298);
													v317 = v314;
													break 'b74;
												} else {
													v317 = v298;
													break 'b74;
												}
											}
											v318 = v317;
											v319 = and_r(v294, v318);
											v320 = any(&v319);
											if v320 {
												v323 = bsl_r(v319, sub_r(v295, splat(1u32 as u32)), v295);
												(v294, v295) = (v319, v323);
												continue 'l69;
											} else {
												v265 = v295;
												break 'b62;
											}
										} else {
											v265 = v295;
											break 'b62;
										}
									}
								}
							} else {
								v265 = v213;
								break 'b62;
							}
						}
						sta_u32(add64(a0, splat64(328u64 as u64)), v91, v213);
						sta_u32(add64(a0, splat64(332u64 as u64)), v91, v265);
						v168 = v91;
						break 'b13;
					} else {
						v168 = v12;
						break 'b13;
					}
				}
			}
		} else {
			v168 = v12;
			break 'b13;
		}
	}
	v169 = bic_r(v6, v168);
	v170 = any(&v169);
	if v170 {
		(v328, v329, v330) = (v169, v75, v74);
		'l29: loop {
			'b42: {
				v331 = any(&v328);
				if v331 {
					v334 = clt_r(v329, v330);
					v335 = and_r(v328, v334);
					v336 = any(&v335);
					if v336 {
						v340 = R(core::array::from_fn(|r| vshlq_u32(add_r(v329, v330).0[r], vdupq_n_s32(-1))));
						v341 = lda_u32(v86, v335);
						v342 = lda_u64(v28, v335);
						v343 = lda_u32(v45, v335);
						v348 = lda_u32(add64(v342, cat_w(add_r(v343, mul_r(splat(4u32 as u32), v340)), R([vdupq_n_u32(0); 2]))), v335);
						v349 = i6be70231629a5792(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v335, a0, v28, v348, v341);
						v351 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v349.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v352 = and_r(v335, v351);
						v353 = bic_r(v335, v351);
						v355 = bsl_r(v352, add_r(v340, splat(1u32 as u32)), v329);
						v356 = bsl_r(v353, v340, v330);
						v357 = bic_r(v335, v168);
						(v328, v329, v330) = (v357, v355, v356);
						continue 'l29;
					} else {
						(v360, v361) = (v169, v329);
						break 'b42;
					}
				} else {
					(v360, v361) = (v169, v329);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v362 = any(&v360);
					if v362 {
						'b58: {
							v369 = clt_r(v361, v39);
							v370 = v369;
							v371 = and_r(v360, v370);
							v372 = any(&v371);
							if v372 {
								v375 = lda_u32(v86, v371);
								v376 = lda_u64(v28, v371);
								v377 = lda_u32(v45, v371);
								v382 = lda_u32(add64(v376, cat_w(add_r(v377, mul_r(splat(4u32 as u32), v361)), R([vdupq_n_u32(0); 2]))), v371);
								v383 = i6be70231629a5792(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v371, a0, v28, v382, v375);
								v385 = bsl_r(v371, ceq_r(v383, splat((0i64 as i32) as u32)), v369);
								v388 = v385;
								break 'b58;
							} else {
								v388 = v369;
								break 'b58;
							}
						}
						v389 = v388;
						v390 = and_r(v360, v389);
						v391 = any(&v390);
						if v391 {
							v394 = bsl_r(v390, add_r(v361, splat(1u32 as u32)), v361);
							v395 = bic_r(v390, v168);
							(v360, v361) = (v395, v394);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				sta_u32(add64(a0, splat64(328u64 as u64)), v169, v329);
				sta_u32(add64(a0, splat64(332u64 as u64)), v169, v361);
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3da8ab2778894898(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v56: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u64;
	let mut v194: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: R<2>;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v249: R<2>;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u64;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v277: u32;
	let mut v278: u64;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v294: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v309: u32;
	let mut v310: u64;
	let mut v311: u64;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v321: R<2>;
	v14 = k;
	v56 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v14, v111);
		v113 = bic_r(v14, v112);
		v114 = any(&v113);
		if v114 {
			v126 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v127 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v113, v66, v126);
			v129 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v130 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v113, v66, v129);
			v132 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v136 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v132 as u32), v94), splat(3u32 as u32))));
			v139 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v113, v136), 1);
			v140 = (((v83 as u64)) as *const u32).read_unaligned();
			v143 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v144 = and_r(v113, v143);
			v145 = orr_r(v112, v144);
			v146 = bic_r(v113, v145);
			v147 = any(&v146);
			if v147 {
				v150 = v80.wrapping_add(20u64);
				v151 = (((v150 as u64)) as *const u32).read_unaligned();
				v152 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v146, v66, v151);
				v153 = i2298bc2a6b8fbcac(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v146, v127, v152, v130, v94, v140, 2u32);
				v155 = ceq_r(v153, splat(4294967295u32 as u32));
				v156 = and_r(v146, v155);
				v157 = orr_r(v145, v156);
				v158 = bic_r(v146, v157);
				v159 = any(&v158);
				if v159 {
					'b17: {
						v162 = (cx.fp as u64).wrapping_add(21248);
						v163 = v80.wrapping_add(24u64);
						v164 = (((v163 as u64)) as *const u32).read_unaligned();
						v165 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v164);
						v167 = (((v80.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v168 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v167);
						v170 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v172 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v174 = (((v80.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v175 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v174);
						v176 = (cx.fp as u64).wrapping_add(23040);
						ifa8d67ca11f4601d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v80, v165, v168, 8u32, v170, v172, v175);
						v178 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v178 as u64) as *const u8, (v176 as u64) as *mut u8, 56);
						core::ptr::copy((v176 as u64) as *const u8, (v162 as u64) as *mut u8, 56);
						v181 = i47e2172bd7c62452(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v127, v130, v94, v140);
						v182 = v181;
						v183 = and_r(v158, v182);
						v184 = bic_r(v158, v182);
						v185 = any(&v183);
						if v185 {
							v189 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v190 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v183, v66, v189);
							v193 = v190;
							break 'b17;
						} else {
							v193 = v59;
							break 'b17;
						}
					}
					'b20: {
						v194 = any(&v184);
						if v194 {
							v197 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v198 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v184, v66, v197);
							v199 = bsl_w(v184, splat64(v198 as u64), splat64(v193 as u64));
							v202 = v199;
							break 'b20;
						} else {
							v202 = splat64(v193 as u64);
							break 'b20;
						}
					}
					v203 = and_r(v139, splat(268435455u32 as u32));
					v204 = v80.wrapping_add(8u64);
					v205 = (((v204 as u64)) as *const u32).read_unaligned();
					v206 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v205);
					v207 = v80.wrapping_add(12u64);
					v208 = (((v207 as u64)) as *const u32).read_unaligned();
					v209 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v208);
					v210 = (((v150 as u64)) as *const u32).read_unaligned();
					v211 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v210);
					v212 = (((v163 as u64)) as *const u32).read_unaligned();
					v213 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v212);
					v214 = i02a16937e3696bf8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v127, v206, v209, v211, v213, v162, v130, v94, v153, 2u32);
					v215 = (((v204 as u64)) as *const u32).read_unaligned();
					v216 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v215);
					v217 = (((v207 as u64)) as *const u32).read_unaligned();
					v218 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v217);
					v219 = (((v150 as u64)) as *const u32).read_unaligned();
					v220 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v219);
					v221 = (((v163 as u64)) as *const u32).read_unaligned();
					v222 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v221);
					v223 = i9d52902b305beb33(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, splat64(v66 as u64), splat64(v127 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v220 as u64), splat64(v222 as u64), splat64(v162 as u64), splat64(v130 as u64), v94, v153, 2u32, v202, v203);
					v224 = add_r(v203, v223);
					(v226, v227) = (v158, v224);
					'l21: loop {
						'b26: {
							v228 = any(&v226);
							if v228 {
								v239 = clt_r(v227, add_r(v203, v214));
								v240 = and_r(v226, v239);
								v241 = any(&v240);
								if v241 {
									i6db72ce3db4175ae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v240, v202, v227);
									v245 = bic_r(v240, v157);
									v246 = any(&v245);
									if v246 {
										v249 = add_r(v227, splat(1u32 as u32));
										(v226, v227) = (v245, v249);
										continue 'l21;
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
						'b33: {
							v230 = ceq_r(v181, R([vdupq_n_u32(0); 2]));
							v232 = and_r(v230, cne_r(v223, splat(0u32 as u32)));
							v233 = v232;
							v234 = and_r(v158, v233);
							v235 = any(&v234);
							if v235 {
								v252 = (((v163 as u64)) as *const u32).read_unaligned();
								v253 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v234, v66, v252);
								v254 = v253.wrapping_add(328u64);
								v255 = { let a = [(v254 as u64); 8]; let xs = words2(v223); let ys = [0; 8]; let b = bits(&v234); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v258 = clt_r(add_r(v255, v223), v255);
								v259 = and_r(v234, v258);
								v260 = any(&v259);
								if v260 {
									{ let b = bits(&v259); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v254.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b33;
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
						'b36: {
							if v235 {
								v268 = ia79410604c060200(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v234, v127, v153);
								v269 = bsl_r(v234, v268, v232);
								v272 = v269;
								break 'b36;
							} else {
								v272 = v232;
								break 'b36;
							}
						}
						'b41: {
							v273 = v272;
							v274 = and_r(v158, v273);
							v275 = any(&v274);
							if v275 {
								v277 = (((v163 as u64)) as *const u32).read_unaligned();
								v278 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v274, v66, v277);
								v279 = v278.wrapping_add(376u64);
								v280 = { let a = [(v279 as u64); 8]; let xs = words2(v223); let ys = [0; 8]; let b = bits(&v274); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v283 = clt_r(add_r(v280, v223), v280);
								v284 = and_r(v274, v283);
								v285 = any(&v284);
								if v285 {
									{ let b = bits(&v284); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b41;
								} else {
									break 'b41;
								}
							} else {
								break 'b41;
							}
						}
						'b44: {
							v288 = v230;
							v289 = and_r(v158, v288);
							v290 = bic_r(v158, v288);
							v291 = any(&v289);
							if v291 {
								v297 = (((v150 as u64)) as *const u32).read_unaligned();
								v298 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v289, v66, v297);
								v299 = ic915b70cdf69be8b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v289, v66, v127, v298, v162, v130, v94, v153);
								v302 = v299;
								break 'b44;
							} else {
								v302 = splat(v56 as u32);
								break 'b44;
							}
						}
						v303 = bsl_r(v290, splat(0u32 as u32), v302);
						v305 = cne_r(v303, splat(0u32 as u32));
						v306 = and_r(v158, v305);
						v307 = any(&v306);
						if v307 {
							v309 = (((v163 as u64)) as *const u32).read_unaligned();
							v310 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v306, v66, v309);
							v311 = v310.wrapping_add(336u64);
							v312 = { let a = [(v311 as u64); 8]; let xs = words2(v303); let ys = [0; 8]; let b = bits(&v306); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v315 = clt_r(add_r(v312, v303), v312);
							v316 = and_r(v306, v315);
							v317 = any(&v316);
							if v317 {
								{ let b = bits(&v316); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v311.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								return ;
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
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3da91752381c6e44(cx: Cx) {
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
	ife77a9c24e341c51(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

