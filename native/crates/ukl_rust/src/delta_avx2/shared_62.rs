//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_run_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e60e84aa1d774d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v95: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v163: bool;
	let mut v150: R<1>;
	let mut v199: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v165: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v178: R<1>;
	let mut v184: R<1>;
	let mut v190: R<1>;
	let mut v197: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v253: bool;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v243: R<1>;
	let mut v267: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	'b5: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v37 = (l64(a0)[first(&v4)] as u64);
		v39 = eq64(a0, splat64(v37 as u64));
		v40 = bic_r(v4, v39);
		v41 = (l64(a4)[first(&v4)] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v4, v43);
		v45 = orr_r(v40, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u64(add64(a0, splat64(216u64 as u64)), v4);
			v51 = lda_u32(add64(v49, splat64(360u64 as u64)), v4);
			v53 = ceq_r(v51, splat(0u32 as u32));
			v54 = and_r(v4, v53);
			v55 = bic_r(v4, v54);
			v56 = any(&v55);
			if v56 {
				v63 = lda_u64(add64(a0, splat64(224u64 as u64)), v55);
				v64 = add64(a0, splat64(208u64 as u64));
				v65 = fla(cx.fp as u64 + 18944, 48);
				cpy(at((cx.fp as u64 + 18944), iota(0), 48), l64(v64), &v55, 48);
				v67 = ld_u64(((cx.fp as u64 + 18944)) as *const u8, iota(0), 48);
				v68 = fla(cx.fp as u64 + 18968, 48);
				v69 = ld_u32(((cx.fp as u64 + 18968)) as *const u8, iota(0), 48);
				v74 = lda_u32(add64(v67, mul64(cat_w(add_r(v69, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v55);
				v75 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v55, a0, v74);
				v76 = add64(a0, splat64(176u64 as u64));
				v77 = lda_u64(v76, v55);
				v78 = ic362ecc0ed5000ce(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v55, v77, a1);
				v80 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v51));
				v83 = lda_u32(add64(v63, cat_w(v80, R([vdupq_n_u32(0); 1]))), v55);
				(v86, v87, v88, v89, v90, v91, v92) = (v55, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
				'l6: loop {
					'b11: {
						v93 = any(&v86);
						if v93 {
							v103 = clt_r(v87, v83);
							v106 = and_r(v103, ceq_r(v88, splat(4294967295u32 as u32)));
							v107 = and_r(v86, v106);
							v108 = any(&v107);
							if v108 {
								'b16: {
									v111 = bsl_r(v107, v80, v89);
									v112 = add_r(v111, splat(4u32 as u32));
									v113 = mul_r(splat(5u32 as u32), v87);
									v119 = lda_u32(add64(v63, cat_w(add_r(v112, mul_r(splat(4u32 as u32), add_r(v113, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
									v120 = bsl_r(v107, v119, v90);
									v121 = ceq_r(v120, a2);
									v122 = v121;
									v123 = and_r(v107, v122);
									v124 = any(&v123);
									if v124 {
										v127 = bsl_r(v123, v80, v91);
										v128 = add_r(v127, splat(4u32 as u32));
										v134 = lda_u32(add64(v63, cat_w(add_r(v128, mul_r(splat(4u32 as u32), add_r(v113, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v123);
										v135 = bsl_r(v123, v134, v92);
										v137 = bsl_r(v123, ceq_r(v135, v78), v121);
										(v140, v141, v142) = (v137, v127, v135);
										break 'b16;
									} else {
										(v140, v141, v142) = (v121, v91, v92);
										break 'b16;
									}
								}
								v143 = v140;
								v144 = and_r(v107, v143);
								v145 = bsl_r(v144, v87, v88);
								v146 = bic_r(v107, v54);
								v147 = any(&v146);
								if v147 {
									v150 = bsl_r(v146, add_r(v87, splat(1u32 as u32)), v87);
									(v86, v87, v88, v89, v90, v91, v92) = (v146, v150, v145, v111, v120, v141, v142);
									continue 'l6;
								} else {
									v95 = v145;
									break 'b11;
								}
							} else {
								v95 = v88;
								break 'b11;
							}
						} else {
							v95 = v88;
							break 'b11;
						}
					}
					v97 = ceq_r(v95, splat(4294967295u32 as u32));
					v98 = and_r(v55, v97);
					v99 = orr_r(v54, v98);
					v100 = bic_r(v55, v99);
					v101 = any(&v100);
					if v101 {
						v155 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						(v158, v159, v160, v161, v162) = (v100, splat(0u32 as u32), splat(v13 as u32), v155, splat(v13 as u32));
						'l17: loop {
							'b24: {
								v163 = any(&v158);
								if v163 {
									v199 = lda_u64(v76, v158);
									v203 = lda_u32(add64(v199, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v158);
									v204 = bsl_r(v158, v203, v160);
									v206 = clt_r(v159, v204);
									v207 = and_r(v158, v206);
									v208 = any(&v207);
									if v208 {
										'b28: {
											v214 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v159.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v215 = and_r(v207, v214);
											v216 = any(&v215);
											if v216 {
												v223 = bsl_r(v215, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v159)))), v162);
												v224 = i3ab09e5d7cf21ad1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v215, a0, v223);
												v225 = v224;
												v229 = bsl_r(v215, mul_r(eor_r(v161, (lo::<1, 2>(v225))), splat(2246822519u32 as u32)), v161);
												v234 = bsl_r(v215, mul_r(eor_r(v229, (lo::<1, 2>(shr64(v225, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v161);
												(v237, v238) = (v234, v223);
												break 'b28;
											} else {
												(v237, v238) = (v161, v162);
												break 'b28;
											}
										}
										v239 = bic_r(v207, v99);
										v240 = any(&v239);
										if v240 {
											v243 = bsl_r(v239, add_r(v159, splat(1u32 as u32)), v159);
											(v158, v159, v160, v161, v162) = (v239, v243, v204, v237, v238);
											continue 'l17;
										} else {
											v165 = v237;
											break 'b24;
										}
									} else {
										v165 = v161;
										break 'b24;
									}
								} else {
									v165 = v161;
									break 'b24;
								}
							}
							v167 = eor_r(v165, R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
							v169 = lda_u32(add64(v75, splat64(344u64 as u64)), v100);
							v170 = sub_r(v169, splat(1u32 as u32));
							v171 = add_r(v80, splat(4u32 as u32));
							v172 = mul_r(splat(5u32 as u32), v95);
							v178 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v184 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v190 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v197 = lda_u32(add64(v63, cat_w(add_r(v184, mul_r(splat(4u32 as u32), and_r(v167, sub_r(v190, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v100);
							(v246, v247, v248, v249, v250, v251, v252) = (v100, v197, splat(v35 as u32), v99, splat(if v36 { u32::MAX } else { 0 }), a6, a6);
							'l27: loop {
								'b35: {
									v253 = any(&v246);
									if v253 {
										v262 = cne_r(v247, splat(0u32 as u32));
										v263 = and_r(v246, v262);
										v264 = any(&v263);
										if v264 {
											'b40: {
												v267 = sub_r(v247, splat(1u32 as u32));
												v269 = lda_u64(add64(v75, splat64(600u64 as u64)), v263);
												v270 = mul_r(splat(4u32 as u32), v267);
												v275 = lda_u32(add64(v75, add64(v269, cat_w(v270, R([vdupq_n_u32(0); 1])))), v263);
												v276 = bsl_r(v263, v275, v248);
												v278 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v276.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v279 = and_r(v263, v278);
												v280 = bic_r(v263, v279);
												v281 = bic_r(v280, v249);
												v282 = any(&v281);
												if v282 {
													'b41: {
														v285 = fla(cx.fp as u64 + 13312, 48);
														cpy(at((cx.fp as u64 + 13312), iota(0), 48), l64(v64), &v281, 48);
														v287 = fla(cx.fp as u64 + 13356, 48);
														v288 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
														v289 = ceq_r(v288, splat(4u32 as u32));
														v290 = v289;
														v291 = and_r(v281, v290);
														v292 = fla(cx.fp as u64 + 13348, 48);
														v293 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
														v296 = bsl_r(v281, and_r(v289, ceq_r(v293, splat(1u32 as u32))), v250);
														v297 = v296;
														v298 = and_r(v281, v297);
														v299 = any(&v298);
														if v299 {
															v309 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v298, v75, v267, v170);
															v311 = lda_u32(add64(a0, splat64(248u64 as u64)), v298);
															v314 = bsl_r(v298, ge64s(v309, cat_w(v311, R([vdupq_n_u32(0); 1]))), v296);
															v317 = v314;
															break 'b41;
														} else {
															v317 = v296;
															break 'b41;
														}
													}
													v318 = v317;
													v319 = and_r(v281, v318);
													v320 = orr_r(v279, v319);
													v321 = bic_r(v281, v320);
													v322 = bic_r(v321, v249);
													v323 = any(&v322);
													if v323 {
														v325 = iddb9c9eaf42bc22f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v322, a0, a1, v75, v267);
														v327 = ceq_r(v325, R([vdupq_n_u32(0); 1]));
														v328 = and_r(v322, v327);
														v329 = orr_r(v320, v328);
														v330 = bic_r(v322, v329);
														v331 = bic_r(v330, v249);
														v332 = any(&v331);
														if v332 {
															v336 = i9326912c928026ec(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v331, a0, a1, orr_r(v267, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v251);
															v337 = bsl_r(v331, v336, v251);
															if a3 {
																v340 = bsl_r(v331, v336, v252);
																v341 = orr_r(v249, v331);
																(v302, v303, v304, v305) = (v341, v296, v337, v340);
																break 'b40;
															} else {
																(v302, v303, v304, v305) = (v249, v296, v337, v252);
																break 'b40;
															}
														} else {
															(v302, v303, v304, v305) = (v249, v296, v251, v252);
															break 'b40;
														}
													} else {
														(v302, v303, v304, v305) = (v249, v296, v251, v252);
														break 'b40;
													}
												} else {
													(v302, v303, v304, v305) = (v249, v250, v251, v252);
													break 'b40;
												}
											}
											v306 = bic_r(v263, v302);
											v307 = any(&v306);
											if v307 {
												v347 = lda_u32(add64(v63, cat_w(add_r(v178, v270), R([vdupq_n_u32(0); 1]))), v306);
												v348 = bsl_r(v306, v347, v247);
												(v246, v247, v248, v249, v250, v251, v252) = (v306, v348, v276, v302, v303, v304, v305);
												continue 'l27;
											} else {
												(v255, v256, v257) = (v302, v304, v305);
												break 'b35;
											}
										} else {
											(v255, v256, v257) = (v249, v251, v252);
											break 'b35;
										}
									} else {
										(v255, v256, v257) = (v249, v251, v252);
										break 'b35;
									}
								}
								v258 = bic_r(v100, v255);
								v259 = bsl_r(v258, v256, v257);
								v60 = v259;
								break 'b5;
							}
						}
					} else {
						v60 = a6;
						break 'b5;
					}
				}
			} else {
				v60 = a6;
				break 'b5;
			}
		} else {
			v58 = ie6eb6017a3695869(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v37, a1, a2, a3, v41, a5, a6);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e747d06c54cfc4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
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
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a5)[first(&v1)] as u64);
		v20 = eq64(a5, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				if a3 {
					v31 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v35 = v31;
					break 'b6;
				} else {
					v33 = lda_u32(a1, v1);
					v35 = v33;
					break 'b6;
				}
			}
			'b9: {
				if a3 {
					v37 = lda_u32(a1, v1);
					v42 = v37;
					break 'b9;
				} else {
					v40 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v42 = v40;
					break 'b9;
				}
			}
			'b12: {
				v43 = idc8379d0c001cb8b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v35, a4);
				v44 = ceq_r(v43, R([vdupq_n_u32(0); 1]));
				v45 = v44;
				v46 = bic_r(v1, v45);
				v47 = any(&v46);
				if v47 {
					v49 = idc8379d0c001cb8b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v46, a0, v42, a4);
					v50 = bsl_r(v46, v49, v44);
					v53 = v50;
					break 'b12;
				} else {
					v53 = v44;
					break 'b12;
				}
			}
			v54 = v53;
			v55 = and_r(v1, v54);
			v56 = bic_r(v1, v55);
			v57 = any(&v56);
			if v57 {
				'b17: {
					v59 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v56, a0, v35, a4);
					v60 = fla(cx.fp as u64 + 14592, 80);
					v61 = (l64(a0)[first(&v56)] as u64);
					v63 = eq64(a0, splat64(v61 as u64));
					v64 = bic_r(v56, v63);
					v65 = any(&v64);
					if v65 {
						ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v56, a0, v59);
						v69 = fla(cx.fp as u64 + 26624, 80);
						cpyb((cx.fp as u64 + 14592), (cx.fp as u64 + 26624), &v56, 80);
						break 'b17;
					} else {
						ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v56, v61, v59);
						v73 = fla(cx.fp as u64 + 26624, 80);
						cpyb((cx.fp as u64 + 14592), (cx.fp as u64 + 26624), &v56, 80);
						break 'b17;
					}
				}
				'b22: {
					v76 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v56, v60, a4, splat(a2 as u32));
					sta_u64(a5, v56, v76);
					v78 = lda_u64(a5, v56);
					v79 = (words1(v42)[first(&v56)] as u32);
					v80 = if2ad4545b518f6b7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v56, a0, v79, a2, v78);
					v81 = ceq_r(v80, R([vdupq_n_u32(0); 1]));
					v82 = v81;
					v83 = and_r(v56, v82);
					v84 = any(&v83);
					if v84 {
						'b23: {
							v86 = lda_u64(a5, v83);
							v87 = fla(cx.fp as u64 + 14592, 352);
							v88 = fla(cx.fp as u64 + 25856, 352);
							v89 = (l64(a0)[first(&v83)] as u64);
							v91 = eq64(a0, splat64(v89 as u64));
							v92 = bic_r(v83, v91);
							v93 = any(&v92);
							if v93 {
								i53238745dc903850(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v83, a0, v35, a2, v86);
								v100 = fla(cx.fp as u64 + 67072, 352);
								cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 67072), &v83, 352);
								break 'b23;
							} else {
								idba1a422415b611a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v83, v89, v35, a2, v86);
								v104 = fla(cx.fp as u64 + 67072, 352);
								cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 67072), &v83, 352);
								break 'b23;
							}
						}
						cpyb((cx.fp as u64 + 14592), (cx.fp as u64 + 25856), &v83, 352);
						v108 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v83, v87);
						v110 = bsl_r(v83, ceq_r(v108, a4), v81);
						v96 = v110;
						break 'b22;
					} else {
						v96 = v81;
						break 'b22;
					}
				}
				v97 = bsl_r(v56, v96, splat(if false { u32::MAX } else { 0 }));
				v28 = v97;
				break 'b5;
			} else {
				v28 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = i476d8c78cb98d3e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3, a4, v18);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e8baad35da99cb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i9c024fe2b723181c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = id6ebd3fe66b35027(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i86f3ad3f99968fe0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `ix_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id51062a9c2a8d3b8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = iba4ed4c6b08cccba(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `src_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id513a1e0655bb46b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v65: u32;
	let mut v76: u32;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: bool;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: R<2>;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v89: u64;
	let mut v121: u32;
	v5 = k;
	v16 = (cx.fp as u64 + 6400);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v16 as u64) as *mut u8, 176); }
	if a3 {
		'b7: {
			v19 = (cx.fp as u64 + 6576);
			v21 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v22 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v21);
			(((v19 as u64)) as *mut u64).write_unaligned(v22);
			v24 = (cx.fp as u64 + 6584);
			v25 = (((v19 as u64)) as *const u64).read_unaligned();
			(((v24 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(344u64));
			v28 = (cx.fp as u64 + 6600);
			v29 = (((a2 as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(v29);
			v31 = (cx.fp as u64 + 6604);
			v32 = (((v19 as u64)) as *const u64).read_unaligned();
			v34 = (((v32.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v36 = (((v32.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v34 < v36)) {
				v65 = v34;
				break 'b7;
			} else {
				v65 = v36;
				break 'b7;
			}
		}
		(((v31 as u64)) as *mut u32).write_unaligned(v65);
		v67 = (cx.fp as u64 + 6592);
		(((v67 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v69 = (cx.fp as u64 + 6596);
		(((v69 as u64)) as *mut u32).write_unaligned(0u32);
		v71 = (cx.fp as u64 + 19456);
		{ let f = [(v16 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v71 as u64) as *mut u8, 208); }
		return ;
	} else {
		'b8: {
			v39 = (cx.fp as u64 + 13056);
			{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v39 as u64) as *mut u8, 16); }
			v41 = (cx.fp as u64 + 6576);
			(((v41 as u64)) as *mut u64).write_unaligned(0u64);
			v43 = (cx.fp as u64 + 6592);
			v44 = (((v39 as u64)) as *const u32).read_unaligned();
			(((v43 as u64)) as *mut u32).write_unaligned(v44);
			v46 = (cx.fp as u64 + 6596);
			v47 = (cx.fp as u64 + 13060);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			(((v46 as u64)) as *mut u32).write_unaligned(v48);
			v50 = (cx.fp as u64 + 6600);
			v51 = (cx.fp as u64 + 13064);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v50 as u64)) as *mut u32).write_unaligned(v52);
			v54 = (cx.fp as u64 + 6584);
			v55 = (((v39 as u64)) as *const u32).read_unaligned();
			v56 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v55);
			v57 = (((v39 as u64)) as *const u32).read_unaligned();
			v58 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v57);
			v60 = (((v58.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v60 == 810440018u32)) {
				v76 = 344u32;
				break 'b8;
			} else {
				v76 = 432u32;
				break 'b8;
			}
		}
		(((v54 as u64)) as *mut u64).write_unaligned(v56.wrapping_add(((v76 as u64))));
		v80 = (cx.fp as u64 + 6604);
		(((v80 as u64)) as *mut u32).write_unaligned(0u32);
		v82 = (((v39 as u64)) as *const u32).read_unaligned();
		(v84, v85, v86) = (v5, 0u32, v82);
		'l9: loop {
			'b14: {
				v87 = any(&v84);
				if v87 {
					v92 = (((v47 as u64)) as *const u32).read_unaligned();
					v94 = splat(if ((v85 < v92)) { u32::MAX } else { 0 });
					v95 = and_r(v84, v94);
					v96 = any(&v95);
					if v96 {
						v99 = (cx.fp as u64 + 14080);
						v100 = (cx.fp as u64 + 16640);
						ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v95, a0, splat(v86 as u32));
						v102 = fla(cx.fp as u64 + 34816, 80);
						{ let f = at((cx.fp as u64 + 34816), iota(0), 80); core::ptr::copy(f[first(&v95)] as *const u8, (v100 as u64) as *mut u8, 80); }
						{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v95)] as *const u8, (v99 as u64) as *mut u8, 80); }
						v105 = (cx.fp as u64 + 14128);
						v106 = (((v105 as u64)) as *const u32).read_unaligned();
						v107 = (cx.fp as u64 + 14124);
						v108 = (((v107 as u64)) as *const u32).read_unaligned();
						v109 = v106.wrapping_sub(v108);
						v110 = ic95f4a92d04dfbd1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v95, v99);
						v111 = v109.wrapping_add(v110);
						v112 = (((v80 as u64)) as *const u32).read_unaligned();
						(((v80 as u64)) as *mut u32).write_unaligned(v112.wrapping_add(v111));
						v115 = (cx.fp as u64 + 14132);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = if any(&v95) { v116 } else { v86 };
						if v96 {
							v121 = if any(&v95) { v85.wrapping_add(1u32) } else { v85 };
							(v84, v85, v86) = (v95, v121, v117);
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
			v89 = (cx.fp as u64 + 19456);
			{ let f = [(v16 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v89 as u64) as *mut u8, 208); }
			return ;
		}
	}
}

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id51b79007ded254b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		ic7ae3f4e95abbb5a(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 54272, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 54272), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 37888, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 37888), &v2, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 37888, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 37888), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 34816, 64);
		cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 20736), &v2, 64);
		v39 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 64);
		v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
		v43 = cne_r(v41, splat(0u32 as u32));
		v44 = bic_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			v47 = fla(cx.fp as u64 + 25088, 280);
			ib105ae3b779e98fe(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v44, v8, splat64(v36 as u64));
			v49 = fla(cx.fp as u64 + 58880, 280);
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 58880), &v44, 280);
			v51 = fla(cx.fp as u64 + 34816, 280);
			cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 25088), &v44, 280);
			v53 = fla(cx.fp as u64 + 34828, 280);
			v54 = ld_u32(((cx.fp as u64 + 34828)) as *const u8, iota(0), 280);
			v55 = fla(cx.fp as u64 + 34840, 280);
			v56 = ld_u32(((cx.fp as u64 + 34840)) as *const u8, iota(0), 280);
			v57 = mul_r(v54, v56);
			v58 = fla(cx.fp as u64 + 34832, 280);
			v59 = ld_u32(((cx.fp as u64 + 34832)) as *const u8, iota(0), 280);
			v60 = fla(cx.fp as u64 + 34844, 280);
			v61 = ld_u32(((cx.fp as u64 + 34844)) as *const u8, iota(0), 280);
			v63 = add_r(v57, mul_r(v59, v61));
			v64 = fla(cx.fp as u64 + 34836, 280);
			v65 = ld_u32(((cx.fp as u64 + 34836)) as *const u8, iota(0), 280);
			v66 = fla(cx.fp as u64 + 34848, 280);
			v67 = ld_u32(((cx.fp as u64 + 34848)) as *const u8, iota(0), 280);
			v70 = bsl_r(v44, add_r(v63, mul_r(v65, v67)), splat(0u32 as u32));
			v73 = v70;
			break 'b6;
		} else {
			v73 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v73;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id545b3a627fef276(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: u64;
	let mut v168: u64;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: u64;
	let mut v183: R<2>;
	let mut v185: R<1>;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 55296);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v9, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v9, v97);
		v99 = bic_r(v9, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				ic7ae3f4e95abbb5a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v99, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v99, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38400, 64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
				v143 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(8u64 as u64)), v99);
				v148 = ceq_r(cne_r(v145, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v149 = and_r(v99, v148);
				v150 = any(&v149);
				if v150 {
					i75204f45892476f9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v149, v111, v140);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				i5145ae7cff8c9eb8(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v111, v117, v140, 0u64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
				v157 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v159 = lda_u32(add64(v157, splat64(8u64 as u64)), v99);
				v162 = ceq_r(cne_r(v159, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v163 = and_r(v99, v162);
				v164 = any(&v163);
				if v164 {
					v166 = v77.wrapping_add(372u64);
					v168 = (((v140.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v166 as u64)) as *mut u32).write_unaligned(((v168 as u32)));
					break 'b19;
				} else {
					break 'b19;
				}
			}
			cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
			v174 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
			v176 = lda_u32(add64(v174, splat64(8u64 as u64)), v99);
			v178 = cne_r(v176, splat(0u32 as u32));
			v179 = and_r(v99, v178);
			v180 = any(&v179);
			if v180 {
				v182 = v77.wrapping_add(360u64);
				v183 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v185 = lda_u32(add64(v183, splat64(8u64 as u64)), v179);
				(((v182 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v185))[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id56fd7e828030437(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), a1, splat(v14 as u32));
				v17 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5bdd3a5f0dd8bc6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5d40b1f59d4dba5(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v6)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i169cb36a20f02523(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v9 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = ibf4dfd6669d5545f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id61a931603673dd9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v100: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v101: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 37888);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v68 = a4.wrapping_add(v67);
			v69 = a5.wrapping_add(v67);
			v72 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v77 = (((v68.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v78 = cge_r(v72, splat(v77 as u32));
			v79 = v78;
			v80 = bic_r(v5, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v84 = (((v69.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v85 = (v84 != 0u32);
					if v85 {
						v100 = splat(if v85 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v96 = (((v69.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v98 = bsl_r(v80, splat(if ((v96 != 0u32)) { u32::MAX } else { 0 }), splat(if v85 { u32::MAX } else { 0 }));
						v100 = v98;
						break 'b8;
					}
				}
				v101 = bsl_r(v80, v100, v78);
				v88 = v101;
				break 'b7;
			} else {
				v88 = v78;
				break 'b7;
			}
		}
		v89 = v88;
		v90 = and_r(v5, v89);
		v91 = bic_r(v5, v90);
		v92 = any(&v91);
		if v92 {
			v104 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v105 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v91, v47, v104);
			v106 = mul_r(splat(8u32 as u32), v72);
			v109 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(5u32 as u32))));
			v112 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v91, v109), 1);
			v114 = ceq_r(v112, splat(1u32 as u32));
			v115 = and_r(v91, v114);
			v116 = any(&v115);
			if v116 {
				v119 = v105.wrapping_add(372u64);
				v122 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(4u32 as u32))));
				v125 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v115, v122), 1);
				{ let b = bits(&v115); let xs = words1(sub_r(splat(4294967295u32 as u32), v125)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v119 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id628e2d58af140ff(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v10 = fla(cx.fp as u64 + 768, 4);
	v12 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v12, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla(cx.fp as u64 + 1024, 4);
				v25 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id62bbeb8b410b2af(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v187: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v243: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 143360);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				ic7ae3f4e95abbb5a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v66, v69, true);
				v114 = fla(cx.fp as u64 + 145920, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 145920), &v99, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 129536, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 129536), &v99, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 129536, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 129536), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 37632, 104);
				v143 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 126464, 64);
				cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 40960, 104);
				i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, splat64(v144 as u64), v111, v149);
				v152 = fla(cx.fp as u64 + 152064, 104);
				cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 152064), &v99, 104);
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v99, 104);
				v155 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v156 = fla(cx.fp as u64 + 37656, 104);
				v157 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v158 = fla(cx.fp as u64 + 37660, 104);
				v159 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v161 = lda_u32(add64(v155, splat64(36u64 as u64)), v99);
				v163 = cne_r(v161, splat(0u32 as u32));
				v164 = bic_r(v99, v163);
				v165 = bsl_r(v164, v157, v159);
				v166 = fla(cx.fp as u64 + 20152, 208);
				v167 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
				v168 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v167);
				cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v99, 64);
				v170 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v172 = lda_u32(add64(v170, splat64(4u64 as u64)), v99);
				v175 = clt_r(v80, mul_r(v168, v172));
				v176 = and_r(v99, v175);
				v177 = any(&v176);
				if v177 {
					v179 = fla(cx.fp as u64 + 44544, 472);
					i565079d31272bfae(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v176, v111, splat64(v140 as u64));
					v181 = fla(cx.fp as u64 + 163328, 472);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 163328), &v176, 472);
					i254aef3a53916ca9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v176, v111, splat64(v140 as u64), v179, v80);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v99, 64);
				v187 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v189 = lda_u32(add64(v187, splat64(0u64 as u64)), v99);
				v191 = clt_r(v80, v189);
				v192 = and_r(v99, v191);
				v193 = any(&v192);
				if v193 {
					i2626bde3835c7c1f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v192, v111, v117, splat64(v140 as u64), v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v198 = fla(cx.fp as u64 + 59648, 216);
				i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
				v200 = fla(cx.fp as u64 + 141824, 216);
				cpyb((cx.fp as u64 + 59648), (cx.fp as u64 + 141824), &v99, 216);
				v202 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 216);
				v203 = fla(cx.fp as u64 + 66560, 216);
				i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
				cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 141824), &v99, 216);
				v207 = ld_u32(((cx.fp as u64 + 66560).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v208 = add_r(v202, v207);
				cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v99, 64);
				v210 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v212 = lda_u32(add64(v210, splat64(4u64 as u64)), v99);
				v215 = clt_r(v80, mul_r(v208, v212));
				v216 = and_r(v99, v215);
				v217 = any(&v216);
				if v217 {
					v219 = fla(cx.fp as u64 + 73472, 472);
					i565079d31272bfae(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v216, v111, splat64(v140 as u64));
					v221 = fla(cx.fp as u64 + 163328, 472);
					cpyb((cx.fp as u64 + 73472), (cx.fp as u64 + 163328), &v216, 472);
					i5e3010d1d8b61bde(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v216, splat64(v140 as u64), v141, v219, v165, v80);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			v226 = fla(cx.fp as u64 + 88576, 216);
			i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
			cpyb((cx.fp as u64 + 88576), (cx.fp as u64 + 141824), &v99, 216);
			v229 = ld_u32(((cx.fp as u64 + 88576)) as *const u8, iota(0), 216);
			v230 = fla(cx.fp as u64 + 95488, 472);
			i565079d31272bfae(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111, splat64(v140 as u64));
			v232 = fla(cx.fp as u64 + 163328, 472);
			cpyb((cx.fp as u64 + 95488), (cx.fp as u64 + 163328), &v99, 472);
			v235 = ld_u32(((cx.fp as u64 + 95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v239 = clt_r(v80, mul_r(v229, add_r(v235, splat(1u32 as u32))));
			v240 = and_r(v99, v239);
			v241 = any(&v240);
			if v241 {
				v243 = fla(cx.fp as u64 + 110592, 472);
				i565079d31272bfae(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v240, v111, splat64(v140 as u64));
				cpyb((cx.fp as u64 + 110592), (cx.fp as u64 + 163328), &v240, 472);
				i024c9dc8363e1856(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v240, splat64(v140 as u64), v141, v243, v165, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id64a2938494c6375(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v20: i64;
	let mut v23: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v76: bool;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v78: R<1>;
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v209: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v215: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v242: R<1>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		if ((0u32 < a1)) {
			v23 = 0u32;
			'l3: loop {
				'b8: {
					v24 = fla(cx.fp as u64 + 18944, 8);
					v25 = (v23 as u64);
					v27 = add64(a0, splat64(v25.wrapping_mul(80u64) as u64));
					v28 = fla(cx.fp as u64 + 19200, 8);
					v29 = (l64(v27)[first(&v3)] as u64);
					v31 = eq64(v27, splat64(v29 as u64));
					v32 = bic_r(v3, v31);
					v33 = any(&v32);
					if v33 {
						i9892fc4913fd5402(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v27, a2);
						v38 = fla(cx.fp as u64 + 23552, 8);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 23552), &v3, 8);
						break 'b8;
					} else {
						i542f80bece2403d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v29, a2);
						v42 = fla(cx.fp as u64 + 23552, 8);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 23552), &v3, 8);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 19200), &v3, 8);
				v46 = fla(cx.fp as u64 + 1536, 260);
				v47 = v25.wrapping_mul(4u64);
				v48 = add64(v46, splat64(v47 as u64));
				v49 = ld_u32(((cx.fp as u64 + 18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v49, |j| (((cx.fp as u64 + 1536).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v51 = fla(cx.fp as u64 + 9984, 260);
				v52 = add64(v51, splat64(v47 as u64));
				v53 = fla(cx.fp as u64 + 18948, 8);
				v54 = ld_u32(((cx.fp as u64 + 18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v54, |j| (((cx.fp as u64 + 9984).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v56 = any(&v3);
				if v56 {
					v58 = v23.wrapping_add(1u32);
					if v56 {
						if ((v58 < a1)) {
							v23 = v58;
							continue 'l3;
						} else {
							(v66, v67, v68, v69, v70, v71) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v66, v67, v68, v69, v70, v71) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v66, v67, v68, v69, v70, v71) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v66, v67, v68, v69, v70, v71) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		(v73, v74, v75) = (v66, splat(0u32 as u32), splat(4294967295u32 as u32));
		'l7: loop {
			'b15: {
				v76 = any(&v73);
				if v76 {
					v89 = clt_r(v74, splat(a1 as u32));
					v90 = and_r(v73, v89);
					v91 = any(&v90);
					if v91 {
						'b26: {
							v94 = fla(cx.fp as u64 + 1536, 260);
							v95 = cat_w(v74, R([vdupq_n_u32(0); 1]));
							v96 = mul64(v95, splat64(4u64 as u64));
							v97 = add64(v94, v96);
							v98 = lda_u32(v97, v90);
							v99 = fla(cx.fp as u64 + 9984, 260);
							v101 = lda_u32(add64(v99, v96), v90);
							v102 = clt_r(v98, v101);
							v103 = v102;
							v104 = and_r(v90, v103);
							v105 = any(&v104);
							if v105 {
								'b30: {
									v108 = ceq_r(v75, splat(4294967295u32 as u32));
									v109 = v108;
									v110 = bic_r(v104, v109);
									v111 = any(&v110);
									if v111 {
										v122 = add64(a0, mul64(v95, splat64(80u64 as u64)));
										v123 = lda_u32(v97, v110);
										v124 = cat_w(v75, R([vdupq_n_u32(0); 1]));
										v126 = add64(a0, mul64(v124, splat64(80u64 as u64)));
										v129 = lda_u32(add64(v94, mul64(v124, splat64(4u64 as u64))), v110);
										v130 = i660b28c4a4f49f53(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v110, v122, v123, v126, v129);
										v131 = bsl_r(v110, v130, v108);
										v134 = v131;
										break 'b30;
									} else {
										v134 = v108;
										break 'b30;
									}
								}
								v135 = bsl_r(v104, v134, v102);
								v114 = v135;
								break 'b26;
							} else {
								v114 = v102;
								break 'b26;
							}
						}
						v115 = v114;
						v116 = and_r(v90, v115);
						v117 = bsl_r(v116, v74, v75);
						v118 = bic_r(v90, v67);
						v119 = any(&v118);
						if v119 {
							v138 = bsl_r(v118, add_r(v74, splat(1u32 as u32)), v74);
							(v73, v74, v75) = (v118, v138, v117);
							continue 'l7;
						} else {
							v78 = v117;
							break 'b15;
						}
					} else {
						v78 = v75;
						break 'b15;
					}
				} else {
					v78 = v75;
					break 'b15;
				}
			}
			'b29: {
				v79 = bic_r(v66, v67);
				v81 = ceq_r(v78, splat(4294967295u32 as u32));
				v82 = and_r(v79, v81);
				v83 = bsl_r(v82, v68, v69);
				v84 = orr_r(v67, v82);
				v85 = bic_r(v79, v84);
				v86 = any(&v85);
				if v86 {
					'b35: {
						v141 = fla(cx.fp as u64 + 1536, 260);
						v142 = cat_w(v78, R([vdupq_n_u32(0); 1]));
						v144 = add64(v141, mul64(v142, splat64(4u64 as u64)));
						v145 = lda_u32(v144, v85);
						sta_u32(v144, v85, add_r(v145, splat(1u32 as u32)));
						v149 = add64(a0, mul64(v142, splat64(80u64 as u64)));
						v151 = cne_r(lda_u8(add64(v149, splat64(64u64 as u64)), v85), R([vdupq_n_u32(0); 1]));
						v152 = v151;
						v153 = and_r(v85, v152);
						v154 = any(&v153);
						if v154 {
							'b38: {
								v163 = fla(cx.fp as u64 + 19968, 80);
								cpy(at((cx.fp as u64 + 19968), iota(0), 80), l64(v149), &v153, 80);
								v165 = fla(cx.fp as u64 + 20028, 80);
								v166 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
								v168 = ceq_r(v166, splat(4294967295u32 as u32));
								v169 = and_r(v153, v168);
								v170 = bic_r(v153, v168);
								v171 = bsl_w(v169, splat64((0i64 as i64) as u64), v70);
								v172 = any(&v170);
								if v172 {
									v184 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
									v185 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v170, v163, v145, v184);
									v186 = bsl_w(v170, v185, v171);
									v189 = v186;
									break 'b38;
								} else {
									v189 = v171;
									break 'b38;
								}
							}
							v190 = bsl_w(v153, v189, v71);
							v192 = bsl_r(v153, ne64(v190, a2), v151);
							(v175, v176, v177) = (v192, v189, v190);
							break 'b35;
						} else {
							(v175, v176, v177) = (v151, v70, v71);
							break 'b35;
						}
					}
					v178 = v175;
					v179 = and_r(v85, v178);
					v180 = bic_r(v85, v179);
					v181 = bic_r(v180, v84);
					v182 = any(&v181);
					if v182 {
						v194 = i59add2eac3b4dbf5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v181, a0, v78, a2, v145);
						v195 = v194;
						v196 = and_r(v181, v195);
						v197 = orr_r(v179, v196);
						v198 = bic_r(v181, v197);
						v199 = bic_r(v198, v84);
						v200 = any(&v199);
						if v200 {
							'b46: {
								if ((a3 != 0u64)) {
									(v211, v212) = (v199, splat(0u32 as u32));
									'l45: loop {
										'b51: {
											v213 = any(&v211);
											if v213 {
												v227 = lda_u32(add64(v149, splat64(56u64 as u64)), v211);
												v229 = clt_r(v212, v227);
												v230 = and_r(v211, v229);
												v231 = any(&v230);
												if v231 {
													v234 = add_r(a4, v68);
													v235 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v149, v145, v212);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, splat64(a3 as u64), v234, v212, v235);
													v237 = bic_r(v230, v84);
													v238 = any(&v237);
													if v238 {
														v242 = bsl_r(v237, add_r(v212, splat(1u32 as u32)), v212);
														(v211, v212) = (v237, v242);
														continue 'l45;
													} else {
														break 'b51;
													}
												} else {
													break 'b51;
												}
											} else {
												break 'b51;
											}
										}
										v215 = add_r(a4, v68);
										v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v218 = mul_r(splat(4u32 as u32), v215);
										{ let i = words1(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, splat64(a3 as u64), v215, splat(a5 as u32));
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v209 = bsl_r(v199, add_r(v68, splat(1u32 as u32)), v68);
							(v157, v158, v159) = (v209, v176, v177);
							break 'b29;
						} else {
							(v157, v158, v159) = (v68, v176, v177);
							break 'b29;
						}
					} else {
						(v157, v158, v159) = (v68, v176, v177);
						break 'b29;
					}
				} else {
					(v157, v158, v159) = (v68, v70, v71);
					break 'b29;
				}
			}
			v160 = bic_r(v66, v84);
			v161 = any(&v160);
			if v161 {
				(v66, v67, v68, v69, v70, v71) = (v160, v84, v157, v83, v158, v159);
				continue 'l4;
			} else {
				return v83;
			}
		}
	}
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id68d83276d7ac1df(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = add_r(a1, splat(24u32 as u32));
			v17 = lda_u32(add64(a0, cat_w(v14, R([vdupq_n_u32(0); 1]))), v2);
			v19 = v17;
			v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
			v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
			v28 = lda_u32(add64(a0, cat_w(add_r(v23, splat(a2.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i93e654400e83ef09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1, a2);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a1981a3f0faec3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c49d9ece9749b6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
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
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ib7a2253fd7a086c2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i0b32615ad75d6fc9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i819ffa9149343484(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6ebd3fe66b35027(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v64 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id71cd3d8141a1157(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7369f61a4fec745(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v203: u64;
	let mut v204: R<2>;
	let mut v206: R<1>;
	v9 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 55296);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v9, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v9, v98);
		v100 = bic_r(v9, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla(cx.fp as u64 + 19968, 208);
				v113 = fla(cx.fp as u64 + 26624, 208);
				ic7ae3f4e95abbb5a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v67, v70, true);
				v115 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v100, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v100, 208);
				v118 = fla(cx.fp as u64 + 33280, 64);
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v120);
				v122 = fla(cx.fp as u64 + 20172, 208);
				v123 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v124 = fla(cx.fp as u64 + 35328, 64);
				v126 = splat(if ((v121 == v121)) { u32::MAX } else { 0 });
				v127 = bic_r(v100, v126);
				v128 = any(&v127);
				if v128 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, splat64(v121 as u64), v123);
					v132 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v100, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v121, v123);
					v136 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v100, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v100, 64);
				v140 = (((v119 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v140);
				v142 = fla(cx.fp as u64 + 20144, 208);
				v143 = ld_u64(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
				v145 = lda_u32(add64(v143, splat64(340u64 as u64)), v100);
				v148 = bsl_r(v100, cne_r(v145, splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
				v149 = and_r(v100, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla(cx.fp as u64 + 38400, 64);
					cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v149, 64);
					v154 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v154, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v159 = fla(cx.fp as u64 + 38400, 64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
				v161 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v163 = lda_u32(add64(v161, splat64(8u64 as u64)), v100);
				v166 = ceq_r(cne_r(v163, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v167 = and_r(v100, v166);
				v168 = any(&v167);
				if v168 {
					i75204f45892476f9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v167, v112, v141);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v174 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v174);
				i5145ae7cff8c9eb8(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v112, v118, v141, v175);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
				v178 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v180 = lda_u32(add64(v178, splat64(8u64 as u64)), v100);
				v183 = ceq_r(cne_r(v180, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v184 = and_r(v100, v183);
				v185 = any(&v184);
				if v185 {
					v187 = v78.wrapping_add(372u64);
					v189 = (((v141.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v187 as u64)) as *mut u32).write_unaligned(((v189 as u32)));
					break 'b22;
				} else {
					break 'b22;
				}
			}
			cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
			v195 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
			v197 = lda_u32(add64(v195, splat64(8u64 as u64)), v100);
			v199 = cne_r(v197, splat(0u32 as u32));
			v200 = and_r(v100, v199);
			v201 = any(&v200);
			if v201 {
				v203 = v78.wrapping_add(360u64);
				v204 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v206 = lda_u32(add64(v204, splat64(8u64 as u64)), v200);
				(((v203 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v206))[last(&v200)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7411fc8424e9b80(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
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
			v24 = 400u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(a4 as u32))));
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

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id77644679607af03(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v19); stj_u8(v2, splat(((v20 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return v21;
}

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7c7601f6374a5e2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i55c0de7d497c004c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id83e34a2eb81e557(cx: Cx) {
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
	i36280571b752dc40(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8479583af4a656f(cx: Cx) {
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
	i4b5276c69f73657c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

